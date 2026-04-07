package edubba

import (
	"testing"
	"time"
)

func TestLeaderFollowerBasic(t *testing.T) {
	leader := NewLeader()
	if err := leader.RegisterFollower("replica-1"); err != nil {
		t.Fatalf("register: %v", err)
	}

	// Leader appends a decree
	leader.OnDecreeAppended(DecreeEvent{
		Sequence: 1, Hash: [32]byte{1}, ParentHash: [32]byte{0},
		Timestamp: time.Now(),
	})

	status := leader.Status()
	if status.Role != RoleLeader {
		t.Error("should be leader")
	}
	if status.LeaderSequence != 1 {
		t.Errorf("expected seq 1, got %d", status.LeaderSequence)
	}
	if status.FollowerCount != 1 {
		t.Errorf("expected 1 follower, got %d", status.FollowerCount)
	}

	// Follower acks
	if err := leader.OnFollowerAck("replica-1", 1, [32]byte{1}); err != nil {
		t.Fatalf("ack: %v", err)
	}
	if !leader.Status().AllCaughtUp() {
		t.Error("should be caught up after ack")
	}
}

func TestFollowerDetectsChainDivergence(t *testing.T) {
	follower := NewFollower("leader-1")

	// Receive first decree
	err := follower.ReceiveDecree(DecreeEvent{
		Sequence: 1, Hash: [32]byte{0xAA}, ParentHash: [32]byte{0},
	})
	if err != nil {
		t.Fatalf("receive 1: %v", err)
	}

	// Receive second with correct parent
	err = follower.ReceiveDecree(DecreeEvent{
		Sequence: 2, Hash: [32]byte{0xBB}, ParentHash: [32]byte{0xAA},
	})
	if err != nil {
		t.Fatalf("receive 2: %v", err)
	}

	// Receive third with WRONG parent (divergence!)
	err = follower.ReceiveDecree(DecreeEvent{
		Sequence: 3, Hash: [32]byte{0xCC}, ParentHash: [32]byte{0xFF}, // Wrong!
	})
	if err == nil {
		t.Fatal("should detect chain divergence")
	}
	if !follower.Status().ChainDiverged {
		t.Error("divergence flag should be set")
	}
}

func TestFollowerDetectsSequenceGap(t *testing.T) {
	follower := NewFollower("leader-1")

	follower.ReceiveDecree(DecreeEvent{Sequence: 1, Hash: [32]byte{0xAA}})

	// Skip sequence 2 -> gap
	err := follower.ReceiveDecree(DecreeEvent{
		Sequence: 3, Hash: [32]byte{0xCC}, ParentHash: [32]byte{0xAA},
	})
	if err == nil {
		t.Error("should detect sequence gap")
	}
}

func TestLeaderRejectsStaleAck(t *testing.T) {
	leader := NewLeader()
	leader.RegisterFollower("r1")
	leader.OnFollowerAck("r1", 10, [32]byte{})

	err := leader.OnFollowerAck("r1", 5, [32]byte{}) // Stale
	if err == nil {
		t.Error("should reject stale ack")
	}
}

func TestReplicationLag(t *testing.T) {
	leader := NewLeader()
	leader.RegisterFollower("r1")
	leader.RegisterFollower("r2")

	for i := uint64(1); i <= 10; i++ {
		leader.OnDecreeAppended(DecreeEvent{Sequence: i, Hash: [32]byte{byte(i)}})
	}

	// r1 caught up to 8, r2 caught up to 3
	leader.OnFollowerAck("r1", 8, [32]byte{8})
	leader.OnFollowerAck("r2", 3, [32]byte{3})

	status := leader.Status()
	if status.MaxLag() != 7 { // 10 - 3
		t.Errorf("expected max lag 7, got %d", status.MaxLag())
	}
	if status.AllCaughtUp() {
		t.Error("should not be caught up")
	}
}

func TestUnregisterFollower(t *testing.T) {
	leader := NewLeader()
	leader.RegisterFollower("r1")
	leader.UnregisterFollower("r1")

	status := leader.Status()
	if status.FollowerCount != 0 {
		t.Errorf("expected 0 followers, got %d", status.FollowerCount)
	}
}

func TestFollowerCannotRegister(t *testing.T) {
	follower := NewFollower("leader")
	err := follower.RegisterFollower("r1")
	if err == nil {
		t.Error("follower should not register followers")
	}
}

func TestLeaderCannotReceive(t *testing.T) {
	leader := NewLeader()
	err := leader.ReceiveDecree(DecreeEvent{Sequence: 1})
	if err == nil {
		t.Error("leader should not receive decrees")
	}
}
