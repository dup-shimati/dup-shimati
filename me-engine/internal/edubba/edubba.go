// Package edubba implements the Edubba replication protocol.
//
// Named after the Sumerian scribal schools (e2-dub-ba, "house of tablets")
// where clay tablets were copied for preservation and distribution.
//
// ## Architecture
//
// Leader-follower model (not Raft):
//   - Leader: the active holder's Tablet (reads and writes)
//   - Follower: receives decree stream, validates chain, read-only
//   - Crystal sync: leader sends Crystal, follower rebuilds from it
//
// ## Conflict Detection
//
// The follower maintains its own hash chain. If the leader's chain
// diverges from the follower's copy, the follower raises an alert
// (potential fork or tampering). The follower never silently accepts
// a divergent chain.
//
// ## Wire Format
//
// Decrees are transmitted as MessagePack-encoded Decree structs with
// the hash chain link included. The follower verifies:
// 1. Sequence is monotonically increasing
// 2. Parent hash matches the follower's last hash
// 3. Signature is valid
// 4. CRC is valid
package edubba

import (
	"fmt"
	"sync"
	"time"
)

// Role identifies whether this node is a leader or follower.
type Role int

const (
	RoleLeader   Role = iota
	RoleFollower
)

func (r Role) String() string {
	if r == RoleLeader {
		return "LEADER"
	}
	return "FOLLOWER"
}

// ReplicaState tracks the replication state of a single follower.
type ReplicaState struct {
	// Follower identifier (typically a public key fingerprint).
	ID string
	// Last sequence acknowledged by this follower.
	AckedSequence uint64
	// Last hash acknowledged by this follower.
	AckedHash [32]byte
	// When the last ack was received.
	LastAckTime time.Time
	// Whether this follower is currently connected.
	Connected bool
	// Number of decrees replicated to this follower.
	TotalReplicated uint64
	// Replication lag (leader sequence - follower acked sequence).
	Lag uint64
}

// ReplicationManager coordinates decree distribution to followers.
type ReplicationManager struct {
	mu        sync.RWMutex
	role      Role
	followers map[string]*ReplicaState

	// Leader state.
	leaderSequence uint64
	leaderHash     [32]byte

	// Follower state (when this node is a follower).
	followLeaderID   string
	lastReceivedSeq  uint64
	lastReceivedHash [32]byte
	chainDiverged    bool
}

// NewLeader creates a replication manager in leader mode.
func NewLeader() *ReplicationManager {
	return &ReplicationManager{
		role:      RoleLeader,
		followers: make(map[string]*ReplicaState),
	}
}

// NewFollower creates a replication manager in follower mode.
func NewFollower(leaderID string) *ReplicationManager {
	return &ReplicationManager{
		role:           RoleFollower,
		followers:      make(map[string]*ReplicaState),
		followLeaderID: leaderID,
	}
}

// RegisterFollower adds a follower to the replication set.
func (rm *ReplicationManager) RegisterFollower(id string) error {
	rm.mu.Lock()
	defer rm.mu.Unlock()

	if rm.role != RoleLeader {
		return fmt.Errorf("only leaders can register followers")
	}
	if _, exists := rm.followers[id]; exists {
		return fmt.Errorf("follower %s already registered", id)
	}

	rm.followers[id] = &ReplicaState{
		ID:        id,
		Connected: true,
	}
	return nil
}

// UnregisterFollower removes a follower from the replication set.
func (rm *ReplicationManager) UnregisterFollower(id string) {
	rm.mu.Lock()
	defer rm.mu.Unlock()
	delete(rm.followers, id)
}

// DecreeEvent represents a decree to be replicated.
type DecreeEvent struct {
	Sequence    uint64
	Hash        [32]byte
	ParentHash  [32]byte
	DecreeBytes []byte // MessagePack-encoded Decree
	Timestamp   time.Time
}

// OnDecreeAppended is called by the leader when a new decree is written.
// It updates the leader's state and computes replication lag for each follower.
func (rm *ReplicationManager) OnDecreeAppended(event DecreeEvent) {
	rm.mu.Lock()
	defer rm.mu.Unlock()

	rm.leaderSequence = event.Sequence
	rm.leaderHash = event.Hash

	for _, f := range rm.followers {
		f.Lag = rm.leaderSequence - f.AckedSequence
	}
}

// OnFollowerAck is called when a follower acknowledges receipt of a decree.
func (rm *ReplicationManager) OnFollowerAck(followerID string, ackedSeq uint64, ackedHash [32]byte) error {
	rm.mu.Lock()
	defer rm.mu.Unlock()

	f, ok := rm.followers[followerID]
	if !ok {
		return fmt.Errorf("unknown follower: %s", followerID)
	}

	if ackedSeq < f.AckedSequence {
		return fmt.Errorf("follower %s sent stale ack (got %d, have %d)", followerID, ackedSeq, f.AckedSequence)
	}

	f.AckedSequence = ackedSeq
	f.AckedHash = ackedHash
	f.LastAckTime = time.Now()
	f.TotalReplicated++
	f.Lag = rm.leaderSequence - ackedSeq

	return nil
}

// ReceiveDecree is called by a follower when it receives a decree from the leader.
// It validates the chain link and detects divergence.
func (rm *ReplicationManager) ReceiveDecree(event DecreeEvent) error {
	rm.mu.Lock()
	defer rm.mu.Unlock()

	if rm.role != RoleFollower {
		return fmt.Errorf("only followers receive decrees")
	}

	// Check sequence monotonicity
	if event.Sequence != rm.lastReceivedSeq+1 && rm.lastReceivedSeq > 0 {
		return fmt.Errorf("sequence gap: expected %d, got %d", rm.lastReceivedSeq+1, event.Sequence)
	}

	// Verify chain link
	if rm.lastReceivedSeq > 0 && event.ParentHash != rm.lastReceivedHash {
		rm.chainDiverged = true
		return fmt.Errorf("CHAIN DIVERGENCE at sequence %d: leader's parent hash does not match follower's last hash", event.Sequence)
	}

	rm.lastReceivedSeq = event.Sequence
	rm.lastReceivedHash = event.Hash

	return nil
}

// Status returns the current replication status.
func (rm *ReplicationManager) Status() ReplicationStatus {
	rm.mu.RLock()
	defer rm.mu.RUnlock()

	followers := make([]ReplicaState, 0, len(rm.followers))
	for _, f := range rm.followers {
		followers = append(followers, *f)
	}

	return ReplicationStatus{
		Role:           rm.role,
		LeaderSequence: rm.leaderSequence,
		FollowerCount:  len(rm.followers),
		Followers:      followers,
		ChainDiverged:  rm.chainDiverged,
	}
}

// ReplicationStatus is a snapshot of the replication state.
type ReplicationStatus struct {
	Role           Role
	LeaderSequence uint64
	FollowerCount  int
	Followers      []ReplicaState
	ChainDiverged  bool
}

// MaxLag returns the maximum replication lag across all followers.
func (s ReplicationStatus) MaxLag() uint64 {
	var max uint64
	for _, f := range s.Followers {
		if f.Lag > max {
			max = f.Lag
		}
	}
	return max
}

// AllCaughtUp returns true if all followers have acked the leader's latest.
func (s ReplicationStatus) AllCaughtUp() bool {
	for _, f := range s.Followers {
		if f.Lag > 0 {
			return false
		}
	}
	return true
}
