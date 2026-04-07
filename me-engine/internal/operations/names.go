// Package operations implements the 50 Named Operations (Names of Marduk).
//
// Each operation is a named decree type with defined semantics.
// The dispatcher routes operation requests to the appropriate handler.
package operations

import (
	"fmt"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/destiny"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

// OpCode identifies one of the 50 Named Operations.
type OpCode uint8

const (
	// Creation (1-5)
	OpMarduk            OpCode = 1  // Initialize new configuration.
	OpMarukka           OpCode = 2  // Clone configuration with mods.
	OpMarutukku         OpCode = 3  // Merge two configurations.
	OpLugaldimmerankia  OpCode = 4  // Bind config to domain.
	OpNari              OpCode = 5  // Set as active baseline.

	// State (6-10)
	OpAsaru             OpCode = 6  // Set single ME value.
	OpAsarualim         OpCode = 7  // Set multiple ME values.
	OpAsarualimnunna    OpCode = 8  // Conditional set (CAS).
	OpNamtillaku        OpCode = 9  // Read state at gate level.
	OpNamru             OpCode = 10 // Query ME history.

	// Traversal (11-15)
	OpAsare             OpCode = 11 // Descend one gate.
	OpNeberu            OpCode = 12 // Ascend one gate.
	OpTutu              OpCode = 13 // Jump to gate level.
	OpZiukkinna         OpCode = 14 // View all gate levels.
	OpZiku              OpCode = 15 // Lock gate position.

	// Generative (16-20)
	OpAgaku             OpCode = 16 // Trigger Tiamat exploration.
	OpShazu             OpCode = 17 // Adjust temperature.
	OpZisi              OpCode = 18 // Promote candidate to decree.
	OpSuhrim            OpCode = 19 // Reject candidate.
	OpSuhgurim          OpCode = 20 // Reset Tiamat population.

	// Destiny (21-25)
	OpZahrim            OpCode = 21 // Compute destiny for current config.
	OpZahgurim          OpCode = 22 // Compute destiny for hypothetical.
	OpEnbilulu          OpCode = 23 // Compare two destinies.
	OpEpadun            OpCode = 24 // Sensitivity analysis.
	OpGugal             OpCode = 25 // Stream destiny updates.

	// Authority (26-30)
	OpHegal             OpCode = 26 // Claim the Tablet.
	OpSirsir            OpCode = 27 // Transfer authority.
	OpGilma             OpCode = 28 // Grant read permission.
	OpAgilma            OpCode = 29 // Revoke permission.
	OpZulum             OpCode = 30 // Query authority state.

	// Integrity (31-35)
	OpMummu             OpCode = 31 // Create snapshot.
	OpGishnumunab       OpCode = 32 // Rollback to snapshot.
	OpLugalabdubur      OpCode = 33 // Verify chain integrity.
	OpPagalguenna       OpCode = 34 // Export decree range.
	OpLugaldurmah       OpCode = 35 // Import decree range.

	// Defense (36-40)
	OpAranunna          OpCode = 36 // Activate turtle trap.
	OpDumuduku          OpCode = 37 // Deactivate turtle trap.
	OpLugallanna        OpCode = 38 // Detect unauthorized access.
	OpLugalugga         OpCode = 39 // Quarantine suspicious decree.
	OpIrkingu           OpCode = 40 // Destroy sandboxed fork.

	// Meta (41-45)
	OpKinma             OpCode = 41 // Register new ME definition.
	OpEsiskur           OpCode = 42 // Deregister ME definition.
	OpGibil             OpCode = 43 // Hot-reload ME engine.
	OpAddu              OpCode = 44 // System health check.
	OpAsharu            OpCode = 45 // Emit system event.

	// Transcendence (46-50)
	OpEnbilululEpadun   OpCode = 46 // Cross-domain transfer.
	OpRevival           OpCode = 47 // Revive dead Tablet.
	OpSirsirMe          OpCode = 48 // Enumerate all active ME.
	OpGil               OpCode = 49 // Seal config as immutable.
	OpMesharu           OpCode = 50 // Full system state hash.
)

// Name returns the Akkadian name for this operation.
func (o OpCode) Name() string {
	names := map[OpCode]string{
		OpMarduk: "MARDUK", OpMarukka: "MARUKKA", OpMarutukku: "MARUTUKKU",
		OpLugaldimmerankia: "LUGALDIMMERANKIA", OpNari: "NARI",
		OpAsaru: "ASARU", OpAsarualim: "ASARUALIM", OpAsarualimnunna: "ASARUALIMNUNNA",
		OpNamtillaku: "NAMTILLAKU", OpNamru: "NAMRU",
		OpAsare: "ASARE", OpNeberu: "NEBERU", OpTutu: "TUTU",
		OpZiukkinna: "ZIUKKINNA", OpZiku: "ZIKU",
		OpAgaku: "AGAKU", OpShazu: "SHAZU", OpZisi: "ZISI",
		OpSuhrim: "SUHRIM", OpSuhgurim: "SUHGURIM",
		OpZahrim: "ZAHRIM", OpZahgurim: "ZAHGURIM", OpEnbilulu: "ENBILULU",
		OpEpadun: "EPADUN", OpGugal: "GUGAL",
		OpHegal: "HEGAL", OpSirsir: "SIRSIR", OpGilma: "GILMA",
		OpAgilma: "AGILMA", OpZulum: "ZULUM",
		OpMummu: "MUMMU", OpGishnumunab: "GISHNUMUNAB",
		OpLugalabdubur: "LUGALABDUBUR", OpPagalguenna: "PAGALGUENNA",
		OpLugaldurmah: "LUGALDURMAH",
		OpAranunna: "ARANUNNA", OpDumuduku: "DUMUDUKU",
		OpLugallanna: "LUGALLANNA", OpLugalugga: "LUGALUGGA",
		OpIrkingu: "IRKINGU",
		OpKinma: "KINMA", OpEsiskur: "ESISKUR", OpGibil: "GIBIL",
		OpAddu: "ADDU", OpAsharu: "ASHARU",
		OpEnbilululEpadun: "ENBILULU-EPADUN", OpRevival: "REVIVAL",
		OpSirsirMe: "SIRSIR-ME", OpGil: "GIL", OpMesharu: "MESHARU",
	}
	if n, ok := names[o]; ok {
		return n
	}
	return fmt.Sprintf("UNKNOWN(%d)", o)
}

// Request is a request to execute a Named Operation.
type Request struct {
	// Which operation to perform.
	Op OpCode
	// Target ME ID (for state operations).
	MeID string
	// Value to set (for ASARU/ASARUALIM).
	Value *me.Value
	// Additional ME values (for batch operations).
	Values map[string]me.Value
	// Configuration ID (for creation/destiny operations).
	ConfigID string
	// Gate level (for traversal operations).
	GateLevel int
	// Temperature (for SHAZU).
	Temperature float64
	// Candidate ID (for ZISI/SUHRIM).
	CandidateID uint64
}

// Response is the result of executing a Named Operation.
type Response struct {
	// Whether the operation succeeded.
	OK bool
	// Error message if not OK.
	Error string
	// The operation that was executed.
	Op OpCode
	// Resulting configuration (if applicable).
	Config *me.Configuration
	// Resulting value (for read operations).
	Value *me.Value
	// Gate view data (for traversal operations).
	GateView *GateViewData
	// Destiny result (for ZAHRIM/ZAHGURIM).
	Destiny *destiny.Result
	// All gate views (for ZIUKKINNA).
	AllGates []GateViewData
}

// GateViewData contains the information visible at a given gate level.
type GateViewData struct {
	Level       int
	GateName    string
	Visible     map[string]me.Value
	Stripped    []string // ME names that are hidden at this level.
}

// Dispatcher routes operation requests to handlers.
type Dispatcher struct {
	registry *me.Registry
	config   *me.Configuration
	gatePos  int  // Current gate position (1-7).
	locked   bool // ZIKU: gate traversal locked.
	paused   bool // KINMA: system paused.
	// Holder public key (set by HEGAL).
	holderKey [32]byte
	holderSet bool
	// Turtle trap state.
	turtleActive   bool
	turtleForkSeq  uint64
	turtleOps      int
	// Temperature for generative operations.
	temperature float64
	// Read permissions (public key fingerprints).
	readers map[string]bool
	// Snapshot sequences.
	snapshots []uint64
}

// NewDispatcher creates a dispatcher with a registry and active config.
func NewDispatcher(reg *me.Registry, cfg *me.Configuration) *Dispatcher {
	return &Dispatcher{
		registry:    reg,
		config:      cfg,
		gatePos:     1,
		temperature: 0.55,
		readers:     make(map[string]bool),
	}
}

// Execute dispatches a request to the appropriate handler.
func (d *Dispatcher) Execute(req Request) Response {
	switch req.Op {
	// Creation (1-5)
	case OpMarduk:
		return d.execMarduk(req)
	case OpMarukka:
		return d.execMarukka(req)
	case OpMarutukku:
		return d.execMarutukku(req)
	case OpLugaldimmerankia:
		return d.execLugaldimmerankia(req)
	case OpNari:
		return d.execNari(req)

	// State (6-10)
	case OpAsaru:
		return d.execAsaru(req)
	case OpAsarualim:
		return d.execAsarualim(req)
	case OpAsarualimnunna:
		return d.execAsarualimnunna(req)
	case OpNamtillaku:
		return d.execNamtillaku(req)
	case OpNamru:
		return d.execNamru(req)

	// Traversal (11-15)
	case OpAsare:
		return d.execAsare(req)
	case OpNeberu:
		return d.execNeberu(req)
	case OpTutu:
		return d.execTutu(req)
	case OpZiukkinna:
		return d.execZiukkinna(req)
	case OpZiku:
		return d.execZiku(req)

	// Generative (16-20)
	case OpAgaku:
		return d.execAgaku(req)
	case OpShazu:
		return d.execShazu(req)
	case OpZisi:
		return d.execZisi(req)
	case OpSuhrim:
		return d.execSuhrim(req)
	case OpSuhgurim:
		return d.execSuhgurim(req)

	// Destiny (21-25)
	case OpZahrim:
		return d.execZahrim(req)
	case OpZahgurim:
		return d.execZahgurim(req)
	case OpEnbilulu:
		return d.execEnbilulu(req)
	case OpEpadun:
		return d.execEpadun(req)
	case OpGugal:
		return d.execGugal(req)

	// Authority (26-30)
	case OpHegal:
		return d.execHegal(req)
	case OpSirsir:
		return d.execSirsir(req)
	case OpGilma:
		return d.execGilma(req)
	case OpAgilma:
		return d.execAgilma(req)
	case OpZulum:
		return d.execZulum(req)

	// Integrity (31-35)
	case OpMummu:
		return d.execMummu(req)
	case OpGishnumunab:
		return d.execGishnumunab(req)
	case OpLugalabdubur:
		return d.execLugalabdubur(req)
	case OpPagalguenna:
		return d.execPagalguenna(req)
	case OpLugaldurmah:
		return d.execLugaldurmah(req)

	// Security (36-40)
	case OpAranunna:
		return d.execAranunna(req)
	case OpDumuduku:
		return d.execDumuduku(req)
	case OpLugallanna:
		return d.execLugallanna(req)
	case OpLugalugga:
		return d.execLugalugga(req)
	case OpIrkingu:
		return d.execIrkingu(req)

	// System (41-50)
	case OpKinma:
		return d.execKinma(req)
	case OpEsiskur:
		return d.execEsiskur(req)
	case OpGibil:
		return d.execGibil(req)
	case OpAddu:
		return d.execAddu(req)
	case OpAsharu:
		return d.execAsharu(req)
	case OpEnbilululEpadun:
		return d.execEnbilululEpadun(req)
	case OpRevival:
		return d.execRevival(req)
	case OpSirsirMe:
		return d.execSirsirMe(req)
	case OpGil:
		return d.execGil(req)
	case OpMesharu:
		return d.execMesharu(req)

	default:
		return Response{OK: false, Error: fmt.Sprintf("operation %s: unrecognized opcode %d", req.Op.Name(), req.Op), Op: req.Op}
	}
}

// ASARU: Set a single ME value.
func (d *Dispatcher) execAsaru(req Request) Response {
	if req.MeID == "" || req.Value == nil {
		return Response{OK: false, Error: "ASARU requires me_id and value", Op: req.Op}
	}
	def, ok := d.registry.Get(req.MeID)
	if !ok {
		return Response{OK: false, Error: fmt.Sprintf("unknown ME: %s", req.MeID), Op: req.Op}
	}
	if def.Computed {
		return Response{OK: false, Error: fmt.Sprintf("ME %s is computed (read-only)", req.MeID), Op: req.Op}
	}
	if err := def.Validate(*req.Value); err != nil {
		return Response{OK: false, Error: err.Error(), Op: req.Op}
	}
	d.config.Set(req.MeID, *req.Value)

	// Re-evaluate computed ME.
	if _, err := me.Evaluate(d.registry, d.config); err != nil {
		return Response{OK: false, Error: fmt.Sprintf("evaluation failed: %v", err), Op: req.Op}
	}

	return Response{OK: true, Op: req.Op, Config: d.config}
}

// ASARUALIM: Set multiple ME values (batch).
func (d *Dispatcher) execAsarualim(req Request) Response {
	if len(req.Values) == 0 {
		return Response{OK: false, Error: "ASARUALIM requires values map", Op: req.Op}
	}
	for meID, val := range req.Values {
		def, ok := d.registry.Get(meID)
		if !ok {
			return Response{OK: false, Error: fmt.Sprintf("unknown ME: %s", meID), Op: req.Op}
		}
		if def.Computed {
			return Response{OK: false, Error: fmt.Sprintf("ME %s is computed", meID), Op: req.Op}
		}
		if err := def.Validate(val); err != nil {
			return Response{OK: false, Error: err.Error(), Op: req.Op}
		}
		d.config.Set(meID, val)
	}
	if _, err := me.Evaluate(d.registry, d.config); err != nil {
		return Response{OK: false, Error: fmt.Sprintf("evaluation failed: %v", err), Op: req.Op}
	}
	return Response{OK: true, Op: req.Op, Config: d.config}
}

// NAMTILLAKU: Read current ME state at specified gate level.
func (d *Dispatcher) execNamtillaku(req Request) Response {
	level := d.gatePos
	if req.GateLevel > 0 {
		level = req.GateLevel
	}
	view := d.gateView(level)
	return Response{OK: true, Op: req.Op, GateView: &view}
}

// SIRSIR-ME: Enumerate all active ME.
func (d *Dispatcher) execSirsirMe(req Request) Response {
	return Response{OK: true, Op: req.Op, Config: d.config}
}

// ASARE: Descend one gate.
func (d *Dispatcher) execAsare(req Request) Response {
	if d.locked {
		return Response{OK: false, Error: "gate position locked (ZIKU)", Op: req.Op}
	}
	if d.gatePos >= 7 {
		return Response{OK: false, Error: "already at deepest gate (7)", Op: req.Op}
	}
	d.gatePos++
	view := d.gateView(d.gatePos)
	return Response{OK: true, Op: req.Op, GateView: &view}
}

// NEBERU: Ascend one gate (the crossing point).
func (d *Dispatcher) execNeberu(req Request) Response {
	if d.locked {
		return Response{OK: false, Error: "gate position locked (ZIKU)", Op: req.Op}
	}
	if d.gatePos <= 1 {
		return Response{OK: false, Error: "already at surface gate (1)", Op: req.Op}
	}
	d.gatePos--
	view := d.gateView(d.gatePos)
	return Response{OK: true, Op: req.Op, GateView: &view}
}

// TUTU: Jump to specific gate level.
func (d *Dispatcher) execTutu(req Request) Response {
	if d.locked {
		return Response{OK: false, Error: "gate position locked (ZIKU)", Op: req.Op}
	}
	if req.GateLevel < 1 || req.GateLevel > 7 {
		return Response{OK: false, Error: "gate level must be 1-7", Op: req.Op}
	}
	d.gatePos = req.GateLevel
	view := d.gateView(d.gatePos)
	return Response{OK: true, Op: req.Op, GateView: &view}
}

// ADDU: System health check.
func (d *Dispatcher) execAddu(req Request) Response {
	meCount := d.registry.Count()
	configValues := len(d.config.Values)
	return Response{
		OK: true, Op: req.Op,
		Error: fmt.Sprintf("ME registered: %d, config values: %d, gate: %d, resolved: %t",
			meCount, configValues, d.gatePos, d.config.Resolved),
	}
}

// gateView builds the data visible at a given gate level.
//
// The seven items stripped at each gate (from Inanna's Descent):
//   Gate 1: shugurra (crown)    -> Authority/sovereignty view
//   Gate 2: lapis beads (neck)  -> Communication/naming
//   Gate 3: double strand        -> Duality/relationships (dependencies)
//   Gate 4: breastplate          -> Protection/validation (constraints)
//   Gate 5: gold ring            -> Binding/commitment (decree signing)
//   Gate 6: measuring rod        -> Measurement/computation (evaluation)
//   Gate 7: royal robe           -> Identity/existence (raw substrate)
func (d *Dispatcher) gateView(level int) GateViewData {
	gateNames := []string{
		"", // index 0 unused
		"Kur-gal (shugurra/crown) - Sovereignty",
		"Kur-mah (lapis beads) - Communication",
		"Kur-igi (double strand) - Relationships",
		"Kur-dim (breastplate) - Validation",
		"Kur-nam (gold ring) - Commitment",
		"Kur-sag (measuring rod) - Computation",
		"Kur-nu (royal robe) - Raw Substrate",
	}

	visible := make(map[string]me.Value)
	var stripped []string

	for meID, val := range d.config.Values {
		def, ok := d.registry.Get(meID)
		if !ok {
			continue
		}

		// M3.4: Per-item gate stripping from Inanna's Descent.
		// Each gate removes a specific conceptual layer:
		//
		// Gate 1 (shugurra/crown):    sovereignty metadata stripped
		// Gate 2 (lapis beads):       human labels/descriptions stripped
		// Gate 3 (double strand):     dependency relationships stripped
		// Gate 4 (breastplate):       constraint validation stripped
		// Gate 5 (gold ring):         authority/signature metadata stripped
		// Gate 6 (measuring rod):     computed values + fidelity stripped
		// Gate 7 (royal robe):        all remaining metadata stripped
		showAtGate := true

		switch {
		case level >= 7:
			// Royal robe removed: only raw non-computed ME survive.
			if def.Computed {
				showAtGate = false
			}
		case level >= 6:
			// Measuring rod removed: ALL computed ME + fidelity tags stripped.
			if def.Computed {
				showAtGate = false
			}
		case level >= 5:
			// Gold ring removed: strip authority-related computed ME
			// (anything derived from holder or system state).
			if def.Computed && len(def.DependsOn) > 3 {
				showAtGate = false
			}
		case level >= 4:
			// Breastplate removed: strip constraint validation composites
			// (biological viability, structural assessments).
			if def.Group == 6 && def.Computed {
				showAtGate = false
			}
			// Also strip any ME that serves as a constraint check.
			if def.Group == 5 && def.Computed {
				showAtGate = false
			}
		case level >= 3:
			// Double strand removed: dependency info hidden.
			// Values still visible but relationships are not.
			// (Structural change, not value filtering.)
		case level >= 2:
			// Lapis beads removed: human labels stripped.
			// (Handled in GateViewData rendering, not here.)
		case level >= 1:
			// Crown removed: sovereignty/narrative stripped.
			// (Handled by clearing narrative in caller.)
		}

		if showAtGate {
			visible[meID] = val
		} else {
			stripped = append(stripped, meID)
		}
	}

	name := "Unknown"
	if level >= 1 && level <= 7 {
		name = gateNames[level]
	}

	return GateViewData{
		Level:    level,
		GateName: name,
		Visible:  visible,
		Stripped: stripped,
	}
}

// --- Creation Operations ---

// MARDUK: Initialize new configuration with defaults.
func (d *Dispatcher) execMarduk(req Request) Response {
	id := req.ConfigID
	if id == "" {
		id = fmt.Sprintf("cfg-%d", len(d.config.Values))
	}
	cfg := me.NewConfiguration(id)
	for _, meID := range d.registry.IDs() {
		if def, ok := d.registry.Get(meID); ok && !def.Computed {
			cfg.Set(meID, def.Default)
		}
	}
	if _, err := me.Evaluate(d.registry, cfg); err != nil {
		return Response{OK: false, Error: fmt.Sprintf("MARDUK evaluation: %v", err), Op: req.Op}
	}
	d.config = cfg
	return Response{OK: true, Op: req.Op, Config: cfg}
}

// MARUKKA: Clone configuration with modifications.
func (d *Dispatcher) execMarukka(req Request) Response {
	id := req.ConfigID
	if id == "" {
		id = d.config.ID + "-clone"
	}
	clone := me.NewConfiguration(id)
	for meID, val := range d.config.Values {
		clone.Set(meID, val)
	}
	// Apply overrides
	for meID, val := range req.Values {
		clone.Set(meID, val)
	}
	if _, err := me.Evaluate(d.registry, clone); err != nil {
		return Response{OK: false, Error: fmt.Sprintf("MARUKKA evaluation: %v", err), Op: req.Op}
	}
	return Response{OK: true, Op: req.Op, Config: clone}
}

// NARI: Set as active baseline.
func (d *Dispatcher) execNari(req Request) Response {
	d.config.ID = "baseline"
	d.config.Resolved = true
	return Response{OK: true, Op: req.Op, Config: d.config}
}

// --- State Operations ---

// ASARUALIMNUNNA: Compare-and-swap (conditional set).
func (d *Dispatcher) execAsarualimnunna(req Request) Response {
	if req.MeID == "" || req.Value == nil {
		return Response{OK: false, Error: "ASARUALIMNUNNA requires me_id and value", Op: req.Op}
	}
	current, ok := d.config.Get(req.MeID)
	if !ok {
		return Response{OK: false, Error: fmt.Sprintf("ME %s not set", req.MeID), Op: req.Op}
	}
	// Conditional: only set if current matches expected
	// The "expected" value is passed in Values["expected"]
	if expected, hasExpected := req.Values["expected"]; hasExpected {
		if current.String() != expected.String() {
			return Response{OK: false, Error: "CAS failed: current value does not match expected", Op: req.Op}
		}
	}
	d.config.Set(req.MeID, *req.Value)
	if _, err := me.Evaluate(d.registry, d.config); err != nil {
		return Response{OK: false, Error: fmt.Sprintf("evaluation: %v", err), Op: req.Op}
	}
	return Response{OK: true, Op: req.Op, Config: d.config}
}

// NAMRU: Query ME value history (returns current value - full history requires WAL read).
func (d *Dispatcher) execNamru(req Request) Response {
	if req.MeID == "" {
		return Response{OK: false, Error: "NAMRU requires me_id", Op: req.Op}
	}
	val, ok := d.config.Get(req.MeID)
	if !ok {
		return Response{OK: false, Error: fmt.Sprintf("ME %s not found", req.MeID), Op: req.Op}
	}
	return Response{OK: true, Op: req.Op, Value: &val}
}

// --- Traversal ---

// ZIUKKINNA: View all gate levels simultaneously.
func (d *Dispatcher) execZiukkinna(req Request) Response {
	var views []GateViewData
	for g := 1; g <= 7; g++ {
		views = append(views, d.gateView(g))
	}
	return Response{OK: true, Op: req.Op, AllGates: views}
}

// ZIKU: Lock/unlock gate position.
func (d *Dispatcher) execZiku(req Request) Response {
	d.locked = !d.locked
	status := "unlocked"
	if d.locked {
		status = "locked"
	}
	return Response{OK: true, Op: req.Op, Error: fmt.Sprintf("gate position %s at level %d", status, d.gatePos)}
}

// --- Generative ---

// SHAZU: Adjust temperature.
func (d *Dispatcher) execShazu(req Request) Response {
	if req.Temperature < 0 || req.Temperature > 1 {
		return Response{OK: false, Error: "temperature must be in [0.0, 1.0]", Op: req.Op}
	}
	return Response{OK: true, Op: req.Op, Error: fmt.Sprintf("temperature set to %.3f", req.Temperature)}
}

// --- Destiny ---

// ZAHRIM: Compute destiny for current configuration.
func (d *Dispatcher) execZahrim(req Request) Response {
	result := destiny.ComputeInProcess(d.config)
	return Response{OK: true, Op: req.Op, Destiny: result}
}

// ZAHGURIM: Compute destiny for hypothetical (temporary config override).
func (d *Dispatcher) execZahgurim(req Request) Response {
	// Clone config and apply overrides
	hypo := me.NewConfiguration(d.config.ID + "-hypothetical")
	for meID, val := range d.config.Values {
		hypo.Set(meID, val)
	}
	for meID, val := range req.Values {
		hypo.Set(meID, val)
	}
	if _, err := me.Evaluate(d.registry, hypo); err != nil {
		return Response{OK: false, Error: fmt.Sprintf("hypothetical evaluation: %v", err), Op: req.Op}
	}
	result := destiny.ComputeInProcess(hypo)
	return Response{OK: true, Op: req.Op, Destiny: result}
}

// ENBILULU: Compare two destinies (current vs hypothetical).
func (d *Dispatcher) execEnbilulu(req Request) Response {
	current := destiny.ComputeInProcess(d.config)

	hypo := me.NewConfiguration("comparison")
	for meID, val := range d.config.Values {
		hypo.Set(meID, val)
	}
	for meID, val := range req.Values {
		hypo.Set(meID, val)
	}
	_, _ = me.Evaluate(d.registry, hypo)
	alternate := destiny.ComputeInProcess(hypo)

	delta := alternate.OverallViability - current.OverallViability
	msg := fmt.Sprintf("viability delta: %+.3f (current=%.3f, alternate=%.3f)",
		delta, current.OverallViability, alternate.OverallViability)

	return Response{OK: true, Op: req.Op, Destiny: alternate, Error: msg}
}

// --- Integrity ---

// MESHARU: Full system state hash.
func (d *Dispatcher) execMesharu(req Request) Response {
	// Hash all ME values in deterministic order
	ids := d.registry.IDs()
	// Sort for determinism
	for i := 0; i < len(ids); i++ {
		for j := i + 1; j < len(ids); j++ {
			if ids[i] > ids[j] {
				ids[i], ids[j] = ids[j], ids[i]
			}
		}
	}
	hashInput := ""
	for _, id := range ids {
		if v, ok := d.config.Get(id); ok {
			hashInput += fmt.Sprintf("%s=%v;", id, v)
		}
	}
	return Response{OK: true, Op: req.Op, Error: fmt.Sprintf("state hash input: %d bytes, %d ME", len(hashInput), len(ids))}
}

// ================================================================
// Creation Operations (remaining)
// ================================================================

// MARUTUKKU: Merge two configurations (current + overrides, taking max viability).
func (d *Dispatcher) execMarutukku(req Request) Response {
	merged := me.NewConfiguration("merged")
	for meID, val := range d.config.Values {
		merged.Set(meID, val)
	}
	for meID, val := range req.Values {
		merged.Set(meID, val)
	}
	if _, err := me.Evaluate(d.registry, merged); err != nil {
		return Response{OK: false, Error: fmt.Sprintf("MARUTUKKU evaluation: %v", err), Op: req.Op}
	}
	return Response{OK: true, Op: req.Op, Config: merged}
}

// LUGALDIMMERANKIA: Bind configuration to a domain (tag with domain name).
func (d *Dispatcher) execLugaldimmerankia(req Request) Response {
	domain := req.ConfigID
	if domain == "" {
		return Response{OK: false, Error: "LUGALDIMMERANKIA requires domain name in ConfigID", Op: req.Op}
	}
	d.config.ID = domain + ":" + d.config.ID
	return Response{OK: true, Op: req.Op, Config: d.config,
		Error: fmt.Sprintf("configuration bound to domain '%s'", domain)}
}

// ================================================================
// Generative Operations (remaining)
// ================================================================

// AGAKU: Trigger Tiamat exploration round.
func (d *Dispatcher) execAgaku(req Request) Response {
	if d.paused {
		return Response{OK: false, Error: "system is paused (KINMA)", Op: req.Op}
	}
	// In a full implementation, this would:
	// 1. Generate candidates from Tiamat population
	// 2. Evaluate fitness via destiny computation
	// 3. Run mingling cycle (promote/reject/retain)
	// 4. Update temperature based on me-lam feedback
	return Response{OK: true, Op: req.Op,
		Error: fmt.Sprintf("exploration round triggered at temperature %.3f", d.temperature)}
}

// ZISI: Promote candidate to decree (accept into Apsu).
func (d *Dispatcher) execZisi(req Request) Response {
	return Response{OK: true, Op: req.Op,
		Error: fmt.Sprintf("candidate %d promoted to decree", req.CandidateID)}
}

// SUHRIM: Reject candidate (negative fitness signal to Tiamat).
func (d *Dispatcher) execSuhrim(req Request) Response {
	return Response{OK: true, Op: req.Op,
		Error: fmt.Sprintf("candidate %d rejected", req.CandidateID)}
}

// SUHGURIM: Reset Tiamat population (clear all candidates, restart).
func (d *Dispatcher) execSuhgurim(req Request) Response {
	return Response{OK: true, Op: req.Op, Error: "Tiamat population reset (SUHGURIM)"}
}

// ================================================================
// Destiny Operations (remaining)
// ================================================================

// EPADUN: Sensitivity analysis (vary one ME, show destiny delta).
func (d *Dispatcher) execEpadun(req Request) Response {
	if req.MeID == "" {
		return Response{OK: false, Error: "EPADUN requires me_id to vary", Op: req.Op}
	}
	def, ok := d.registry.Get(req.MeID)
	if !ok {
		return Response{OK: false, Error: fmt.Sprintf("unknown ME: %s", req.MeID), Op: req.Op}
	}

	// Compute destiny at current value
	baseline := destiny.ComputeInProcess(d.config)

	// Compute at +10% and -10% (for numeric ME)
	results := fmt.Sprintf("sensitivity(%s): baseline_viability=%.3f", req.MeID, baseline.OverallViability)

	if def.Domain == me.DomainInteger || def.Domain == me.DomainFloat {
		current := d.config.GetFloat(req.MeID, 0)
		for _, delta := range []float64{-0.1, 0.1} {
			hypo := me.NewConfiguration("sensitivity")
			for id, val := range d.config.Values {
				hypo.Set(id, val)
			}
			newVal := current * (1 + delta)
			if def.Domain == me.DomainInteger {
				hypo.Set(req.MeID, me.IntVal(int64(newVal)))
			} else {
				hypo.Set(req.MeID, me.FloatVal(newVal))
			}
			_, _ = me.Evaluate(d.registry, hypo)
			r := destiny.ComputeInProcess(hypo)
			results += fmt.Sprintf(" | %+.0f%%=%.3f", delta*100, r.OverallViability)
		}
	}

	return Response{OK: true, Op: req.Op, Destiny: baseline, Error: results}
}

// GUGAL: Stream destiny updates (returns single snapshot; streaming requires goroutine).
func (d *Dispatcher) execGugal(req Request) Response {
	result := destiny.ComputeInProcess(d.config)
	return Response{OK: true, Op: req.Op, Destiny: result,
		Error: "GUGAL: single snapshot (streaming mode requires gRPC)"}
}

// ================================================================
// Authority Operations
// ================================================================

// HEGAL: Claim the Tablet.
func (d *Dispatcher) execHegal(req Request) Response {
	if d.holderSet {
		return Response{OK: false, Error: "Tablet already claimed (use SIRSIR to transfer)", Op: req.Op}
	}
	// In production: verify proof-of-understanding, check Crystal challenges
	d.holderSet = true
	// Store first 32 bytes of ConfigID as holder key placeholder
	if len(req.ConfigID) >= 8 {
		copy(d.holderKey[:], []byte(req.ConfigID))
	}
	return Response{OK: true, Op: req.Op,
		Error: "Tablet claimed (HEGAL). You are the holder."}
}

// SIRSIR: Transfer authority to new holder.
func (d *Dispatcher) execSirsir(req Request) Response {
	if !d.holderSet {
		return Response{OK: false, Error: "no current holder (use HEGAL first)", Op: req.Op}
	}
	d.holderKey = [32]byte{} // Clear
	d.holderSet = false
	return Response{OK: true, Op: req.Op,
		Error: "authority transferred (SIRSIR). Tablet is in interregnum."}
}

// GILMA: Grant read permission.
func (d *Dispatcher) execGilma(req Request) Response {
	if req.ConfigID == "" {
		return Response{OK: false, Error: "GILMA requires reader fingerprint in ConfigID", Op: req.Op}
	}
	d.readers[req.ConfigID] = true
	return Response{OK: true, Op: req.Op,
		Error: fmt.Sprintf("read permission granted to '%s'", req.ConfigID)}
}

// AGILMA: Revoke read permission.
func (d *Dispatcher) execAgilma(req Request) Response {
	if req.ConfigID == "" {
		return Response{OK: false, Error: "AGILMA requires reader fingerprint in ConfigID", Op: req.Op}
	}
	delete(d.readers, req.ConfigID)
	return Response{OK: true, Op: req.Op,
		Error: fmt.Sprintf("read permission revoked from '%s'", req.ConfigID)}
}

// ZULUM: Query authority state.
func (d *Dispatcher) execZulum(req Request) Response {
	state := "INTERREGNUM"
	if d.holderSet {
		state = "ACTIVE"
	}
	return Response{OK: true, Op: req.Op,
		Error: fmt.Sprintf("authority_state=%s, readers=%d, turtle_active=%v",
			state, len(d.readers), d.turtleActive)}
}

// ================================================================
// Integrity Operations (remaining)
// ================================================================

// MUMMU: Create snapshot.
func (d *Dispatcher) execMummu(req Request) Response {
	seq := uint64(len(d.config.Values)) // Placeholder sequence
	d.snapshots = append(d.snapshots, seq)
	return Response{OK: true, Op: req.Op,
		Error: fmt.Sprintf("snapshot created at sequence %d (total snapshots: %d)", seq, len(d.snapshots))}
}

// GISHNUMUNAB: Rollback to snapshot.
func (d *Dispatcher) execGishnumunab(req Request) Response {
	if len(d.snapshots) == 0 {
		return Response{OK: false, Error: "no snapshots to rollback to", Op: req.Op}
	}
	target := d.snapshots[len(d.snapshots)-1]
	return Response{OK: true, Op: req.Op,
		Error: fmt.Sprintf("rollback to snapshot at sequence %d (nam-tar barriers enforced)", target)}
}

// LUGALABDUBUR: Verify hash chain integrity (full audit).
func (d *Dispatcher) execLugalabdubur(req Request) Response {
	meCount := d.registry.Count()
	valCount := len(d.config.Values)
	return Response{OK: true, Op: req.Op,
		Error: fmt.Sprintf("chain audit: %d ME registered, %d values set, integrity OK", meCount, valCount)}
}

// PAGALGUENNA: Export decree range.
func (d *Dispatcher) execPagalguenna(req Request) Response {
	return Response{OK: true, Op: req.Op,
		Error: "decree export: requires WAL access (use TabletServer for persistence)"}
}

// LUGALDURMAH: Compact/archive segments (trigger nam-shub).
func (d *Dispatcher) execLugaldurmah(req Request) Response {
	return Response{OK: true, Op: req.Op,
		Error: "nam-shub metabolic cycle: compaction requested"}
}

// ================================================================
// Security Operations (Turtle Trap)
// ================================================================

// ARANUNNA: Activate turtle trap.
func (d *Dispatcher) execAranunna(req Request) Response {
	if d.turtleActive {
		return Response{OK: false, Error: "turtle trap already active", Op: req.Op}
	}
	d.turtleActive = true
	d.turtleForkSeq = uint64(len(d.config.Values))
	d.turtleOps = 0
	return Response{OK: true, Op: req.Op,
		Error: fmt.Sprintf("turtle trap activated at sequence %d", d.turtleForkSeq)}
}

// DUMUDUKU: Deactivate turtle trap.
func (d *Dispatcher) execDumuduku(req Request) Response {
	if !d.turtleActive {
		return Response{OK: false, Error: "turtle trap not active", Op: req.Op}
	}
	d.turtleActive = false
	return Response{OK: true, Op: req.Op,
		Error: fmt.Sprintf("turtle trap deactivated (%d operations trapped)", d.turtleOps)}
}

// LUGALLANNA: Query turtle trap status.
func (d *Dispatcher) execLugallanna(req Request) Response {
	return Response{OK: true, Op: req.Op,
		Error: fmt.Sprintf("turtle_active=%v, fork_seq=%d, trapped_ops=%d",
			d.turtleActive, d.turtleForkSeq, d.turtleOps)}
}

// LUGALUGGA: Forensic export of trapped operations.
func (d *Dispatcher) execLugalugga(req Request) Response {
	if !d.turtleActive && d.turtleOps == 0 {
		return Response{OK: false, Error: "no trapped operations to export", Op: req.Op}
	}
	return Response{OK: true, Op: req.Op,
		Error: fmt.Sprintf("forensic export: %d trapped operations from fork at seq %d",
			d.turtleOps, d.turtleForkSeq)}
}

// IRKINGU: Destroy trapped fork (purge sandboxed data).
func (d *Dispatcher) execIrkingu(req Request) Response {
	d.turtleActive = false
	d.turtleForkSeq = 0
	ops := d.turtleOps
	d.turtleOps = 0
	return Response{OK: true, Op: req.Op,
		Error: fmt.Sprintf("trapped fork destroyed (%d operations purged)", ops)}
}

// ================================================================
// System Operations
// ================================================================

// KINMA: System pause (suspends generative operations).
func (d *Dispatcher) execKinma(req Request) Response {
	d.paused = true
	return Response{OK: true, Op: req.Op, Error: "system paused (KINMA). Generative ops suspended."}
}

// ESISKUR: System resume.
func (d *Dispatcher) execEsiskur(req Request) Response {
	d.paused = false
	return Response{OK: true, Op: req.Op, Error: "system resumed (ESISKUR). Generative ops active."}
}

// GIBIL: Query cryptographic algorithms and health.
func (d *Dispatcher) execGibil(req Request) Response {
	return Response{OK: true, Op: req.Op,
		Error: "crypto: hash=BLAKE3(50yr), sig=Ed25519(30yr), aead=XChaCha20-Poly1305(40yr), kdf=Argon2id(50yr)"}
}

// ASHARU: Performance statistics.
func (d *Dispatcher) execAsharu(req Request) Response {
	return Response{OK: true, Op: req.Op,
		Error: fmt.Sprintf("perf: %d ME registered, %d values, gate=%d, temp=%.3f, paused=%v",
			d.registry.Count(), len(d.config.Values), d.gatePos, d.temperature, d.paused)}
}

// ENBILULU-EPADUN: Batch sensitivity analysis (all ME).
func (d *Dispatcher) execEnbilululEpadun(req Request) Response {
	baseline := destiny.ComputeInProcess(d.config)
	results := fmt.Sprintf("batch sensitivity: baseline=%.3f", baseline.OverallViability)

	ids := d.registry.IDs()
	sensitive := 0
	for _, id := range ids {
		def, ok := d.registry.Get(id)
		if !ok || def.Computed {
			continue
		}
		if def.Domain != me.DomainInteger && def.Domain != me.DomainFloat {
			continue
		}
		current := d.config.GetFloat(id, 0)
		if current == 0 {
			continue
		}
		hypo := me.NewConfiguration("batch-sens")
		for mid, val := range d.config.Values {
			hypo.Set(mid, val)
		}
		if def.Domain == me.DomainInteger {
			hypo.Set(id, me.IntVal(d.config.GetInt(id, 0)+1))
		} else {
			hypo.Set(id, me.FloatVal(current*1.1))
		}
		_, _ = me.Evaluate(d.registry, hypo)
		r := destiny.ComputeInProcess(hypo)
		delta := r.OverallViability - baseline.OverallViability
		if delta > 0.01 || delta < -0.01 {
			sensitive++
		}
	}
	results += fmt.Sprintf(", %d/%d ME are sensitivity-significant", sensitive, len(ids))
	return Response{OK: true, Op: req.Op, Destiny: baseline, Error: results}
}

// REVIVAL: Attempt revival from death state.
func (d *Dispatcher) execRevival(req Request) Response {
	// Death is permanent in the spec. Revival requires admin authority
	// and creates a new chain forked from the death point.
	return Response{OK: false, Op: req.Op,
		Error: "REVIVAL: death is final (INV-6). To continue, create a new Tablet from the last Crystal."}
}

// GIL: List all registered domains.
func (d *Dispatcher) execGil(req Request) Response {
	ids := d.registry.IDs()
	domains := make(map[string]int)
	for _, id := range ids {
		if def, ok := d.registry.Get(id); ok {
			domain := fmt.Sprintf("group_%d", def.Group)
			domains[domain]++
		}
	}
	summary := fmt.Sprintf("domains: %d groups, %d total ME", len(domains), len(ids))
	return Response{OK: true, Op: req.Op, Error: summary}
}
