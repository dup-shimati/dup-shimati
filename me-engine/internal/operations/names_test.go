package operations

import (
	"testing"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
)

func makeReg() *me.Registry {
	reg := me.NewRegistry()
	_ = reg.Register(&me.Definition{
		ID: "spatial_dimensions", Domain: me.DomainInteger,
		Min: 1, Max: 26, Default: me.IntVal(3),
	})
	_ = reg.Register(&me.Definition{
		ID: "temporal_dimensions", Domain: me.DomainInteger,
		Min: 0, Max: 3, Default: me.IntVal(1),
	})
	_ = reg.Register(&me.Definition{
		ID: "compact_dimensions", Domain: me.DomainInteger,
		Min: 0, Max: 22, Default: me.IntVal(7),
	})
	_ = reg.Register(&me.Definition{
		ID: "gravity_coupling", Domain: me.DomainFloat,
		Min: 0, Max: 1, Default: me.FloatVal(5.9e-39),
	})
	_ = reg.Register(&me.Definition{
		ID: "em_coupling", Domain: me.DomainFloat,
		Min: 0, Max: 1, Default: me.FloatVal(7.297e-3),
	})
	return reg
}

func makeDisp() *Dispatcher {
	reg := makeReg()
	cfg := me.NewConfiguration("test")
	cfg.Set("spatial_dimensions", me.IntVal(3))
	cfg.Set("temporal_dimensions", me.IntVal(1))
	cfg.Set("compact_dimensions", me.IntVal(7))
	cfg.Set("gravity_coupling", me.FloatVal(5.9e-39))
	cfg.Set("em_coupling", me.FloatVal(7.297e-3))
	return NewDispatcher(reg, cfg)
}

// ---- All 50 OpCodes have names ----

func TestAllOpsNamed(t *testing.T) {
	for i := OpCode(1); i <= 50; i++ {
		n := i.Name()
		if len(n) > 7 && n[:7] == "UNKNOWN" {
			t.Errorf("op %d has no name", i)
		}
	}
}

// ---- All 50 OpCodes dispatch without panic ----

func TestAllOpsDispatchWithoutPanic(t *testing.T) {
	d := makeDisp()
	for i := OpCode(1); i <= 50; i++ {
		resp := d.Execute(Request{Op: i})
		_ = resp // Just verify no panic
	}
}

// ---- Creation (1-5) ----

func TestMarduk(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpMarduk, ConfigID: "new"})
	if !r.OK {
		t.Fatalf("MARDUK: %s", r.Error)
	}
	if r.Config == nil {
		t.Fatal("MARDUK should return config")
	}
}

func TestMarukka(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpMarukka, Values: map[string]me.Value{
		"spatial_dimensions": me.IntVal(5),
	}})
	if !r.OK {
		t.Fatalf("MARUKKA: %s", r.Error)
	}
	v, _ := r.Config.Get("spatial_dimensions")
	if v.Int != 5 {
		t.Errorf("expected 5, got %d", v.Int)
	}
}

func TestMarutukku(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpMarutukku, Values: map[string]me.Value{
		"spatial_dimensions": me.IntVal(11),
	}})
	if !r.OK {
		t.Fatalf("MARUTUKKU: %s", r.Error)
	}
}

func TestLugaldimmerankia(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpLugaldimmerankia, ConfigID: "physics"})
	if !r.OK {
		t.Fatalf("LUGALDIMMERANKIA: %s", r.Error)
	}
}

func TestNari(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpNari})
	if !r.OK {
		t.Fatalf("NARI: %s", r.Error)
	}
}

// ---- State (6-10) ----

func TestAsaru(t *testing.T) {
	d := makeDisp()
	v := me.IntVal(5)
	r := d.Execute(Request{Op: OpAsaru, MeID: "spatial_dimensions", Value: &v})
	if !r.OK {
		t.Fatalf("ASARU: %s", r.Error)
	}
}

func TestAsarualim(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpAsarualim, Values: map[string]me.Value{
		"spatial_dimensions":  me.IntVal(4),
		"temporal_dimensions": me.IntVal(2),
	}})
	if !r.OK {
		t.Fatalf("ASARUALIM: %s", r.Error)
	}
}

func TestAsarualimnunna(t *testing.T) {
	d := makeDisp()
	v := me.IntVal(5)
	r := d.Execute(Request{Op: OpAsarualimnunna, MeID: "spatial_dimensions", Value: &v,
		Values: map[string]me.Value{"expected": me.IntVal(3)}})
	if !r.OK {
		t.Fatalf("ASARUALIMNUNNA: %s", r.Error)
	}
}

func TestAsarualimnunnaCASFail(t *testing.T) {
	d := makeDisp()
	v := me.IntVal(5)
	r := d.Execute(Request{Op: OpAsarualimnunna, MeID: "spatial_dimensions", Value: &v,
		Values: map[string]me.Value{"expected": me.IntVal(99)}}) // Wrong expected
	if r.OK {
		t.Error("CAS should fail with wrong expected")
	}
}

func TestNamtillaku(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpNamtillaku})
	if !r.OK {
		t.Fatalf("NAMTILLAKU: %s", r.Error)
	}
}

func TestNamru(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpNamru, MeID: "spatial_dimensions"})
	if !r.OK {
		t.Fatalf("NAMRU: %s", r.Error)
	}
	if r.Value == nil {
		t.Fatal("NAMRU should return value")
	}
}

// ---- Traversal (11-15) ----

func TestFullGateTraversal(t *testing.T) {
	d := makeDisp()
	// Descend to 7
	for i := range 6 {
		r := d.Execute(Request{Op: OpAsare})
		if !r.OK {
			t.Fatalf("ASARE %d: %s", i, r.Error)
		}
	}
	if d.gatePos != 7 {
		t.Errorf("expected 7, got %d", d.gatePos)
	}

	// Can't descend further
	r := d.Execute(Request{Op: OpAsare})
	if r.OK {
		t.Error("should fail at gate 7")
	}

	// Ascend back
	for i := range 6 {
		r := d.Execute(Request{Op: OpNeberu})
		if !r.OK {
			t.Fatalf("NEBERU %d: %s", i, r.Error)
		}
	}
	if d.gatePos != 1 {
		t.Errorf("expected 1, got %d", d.gatePos)
	}

	// Can't ascend further
	r = d.Execute(Request{Op: OpNeberu})
	if r.OK {
		t.Error("should fail at gate 1")
	}
}

func TestTutu(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpTutu, GateLevel: 5})
	if !r.OK {
		t.Fatalf("TUTU: %s", r.Error)
	}
	if d.gatePos != 5 {
		t.Errorf("expected 5, got %d", d.gatePos)
	}
}

func TestZiukkinna(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpZiukkinna})
	if !r.OK {
		t.Fatalf("ZIUKKINNA: %s", r.Error)
	}
	if len(r.AllGates) != 7 {
		t.Errorf("expected 7 views, got %d", len(r.AllGates))
	}
}

func TestZikuLocksTraversal(t *testing.T) {
	d := makeDisp()
	d.Execute(Request{Op: OpZiku}) // Lock
	r := d.Execute(Request{Op: OpAsare})
	if r.OK {
		t.Error("traversal should be locked")
	}
	d.Execute(Request{Op: OpZiku}) // Unlock
	r = d.Execute(Request{Op: OpAsare})
	if !r.OK {
		t.Fatalf("traversal should be unlocked: %s", r.Error)
	}
}

// ---- Generative (16-20) ----

func TestAgaku(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpAgaku})
	if !r.OK {
		t.Fatalf("AGAKU: %s", r.Error)
	}
}

func TestAgakuBlockedWhenPaused(t *testing.T) {
	d := makeDisp()
	d.Execute(Request{Op: OpKinma}) // Pause
	r := d.Execute(Request{Op: OpAgaku})
	if r.OK {
		t.Error("AGAKU should fail when paused")
	}
}

func TestShazu(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpShazu, Temperature: 0.8})
	if !r.OK {
		t.Fatalf("SHAZU: %s", r.Error)
	}
}

func TestShazuRejectsInvalid(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpShazu, Temperature: 5.0})
	if r.OK {
		t.Error("should reject temp > 1")
	}
}

func TestZisi(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpZisi, CandidateID: 42})
	if !r.OK {
		t.Fatalf("ZISI: %s", r.Error)
	}
}

func TestSuhrim(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpSuhrim, CandidateID: 7})
	if !r.OK {
		t.Fatalf("SUHRIM: %s", r.Error)
	}
}

func TestSuhgurim(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpSuhgurim})
	if !r.OK {
		t.Fatalf("SUHGURIM: %s", r.Error)
	}
}

// ---- Destiny (21-25) ----

func TestZahrim(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpZahrim})
	if !r.OK {
		t.Fatalf("ZAHRIM: %s", r.Error)
	}
	if r.Destiny == nil {
		t.Fatal("ZAHRIM should return destiny")
	}
	if !r.Destiny.OrbitalStability {
		t.Error("3D should have orbital stability")
	}
}

func TestZahgurim(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpZahgurim, Values: map[string]me.Value{
		"spatial_dimensions": me.IntVal(5),
	}})
	if !r.OK {
		t.Fatalf("ZAHGURIM: %s", r.Error)
	}
	if r.Destiny.OrbitalStability {
		t.Error("5D hypothetical should NOT have orbital stability")
	}
}

func TestEnbilulu(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpEnbilulu, Values: map[string]me.Value{
		"spatial_dimensions": me.IntVal(5),
	}})
	if !r.OK {
		t.Fatalf("ENBILULU: %s", r.Error)
	}
}

func TestEpadun(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpEpadun, MeID: "spatial_dimensions"})
	if !r.OK {
		t.Fatalf("EPADUN: %s", r.Error)
	}
}

func TestGugal(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpGugal})
	if !r.OK {
		t.Fatalf("GUGAL: %s", r.Error)
	}
	if r.Destiny == nil {
		t.Fatal("GUGAL should return destiny snapshot")
	}
}

// ---- Authority (26-30) ----

func TestHegalClaim(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpHegal, ConfigID: "holder-key-placeholder"})
	if !r.OK {
		t.Fatalf("HEGAL: %s", r.Error)
	}
	// Second claim should fail
	r = d.Execute(Request{Op: OpHegal})
	if r.OK {
		t.Error("double claim should fail")
	}
}

func TestSirsirTransfer(t *testing.T) {
	d := makeDisp()
	d.Execute(Request{Op: OpHegal, ConfigID: "holder1"})
	r := d.Execute(Request{Op: OpSirsir})
	if !r.OK {
		t.Fatalf("SIRSIR: %s", r.Error)
	}
}

func TestGilmaAgilma(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpGilma, ConfigID: "reader1"})
	if !r.OK {
		t.Fatalf("GILMA: %s", r.Error)
	}
	r = d.Execute(Request{Op: OpAgilma, ConfigID: "reader1"})
	if !r.OK {
		t.Fatalf("AGILMA: %s", r.Error)
	}
}

func TestZulum(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpZulum})
	if !r.OK {
		t.Fatalf("ZULUM: %s", r.Error)
	}
}

// ---- Integrity (31-35) ----

func TestMummu(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpMummu})
	if !r.OK {
		t.Fatalf("MUMMU: %s", r.Error)
	}
}

func TestGishnumunab(t *testing.T) {
	d := makeDisp()
	d.Execute(Request{Op: OpMummu}) // Create snapshot first
	r := d.Execute(Request{Op: OpGishnumunab})
	if !r.OK {
		t.Fatalf("GISHNUMUNAB: %s", r.Error)
	}
}

func TestGishnumunabNoSnapshot(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpGishnumunab})
	if r.OK {
		t.Error("rollback without snapshot should fail")
	}
}

func TestLugalabdubur(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpLugalabdubur})
	if r.OK {
		t.Fatalf("LUGALABDUBUR claimed success without a log: %s", r.Error)
	}
}

func TestPagalguenna(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpPagalguenna})
	if !r.OK {
		t.Fatalf("PAGALGUENNA: %s", r.Error)
	}
}

func TestLugaldurmah(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpLugaldurmah})
	if !r.OK {
		t.Fatalf("LUGALDURMAH: %s", r.Error)
	}
}

func TestMesharu(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpMesharu})
	if !r.OK {
		t.Fatalf("MESHARU: %s", r.Error)
	}
}

// ---- Security / Turtle Trap (36-40) ----

func TestTurtleTrapLifecycle(t *testing.T) {
	d := makeDisp()

	// Activate
	r := d.Execute(Request{Op: OpAranunna})
	if !r.OK {
		t.Fatalf("ARANUNNA: %s", r.Error)
	}

	// Double activate fails
	r = d.Execute(Request{Op: OpAranunna})
	if r.OK {
		t.Error("double activate should fail")
	}

	// Status
	r = d.Execute(Request{Op: OpLugallanna})
	if !r.OK {
		t.Fatalf("LUGALLANNA: %s", r.Error)
	}

	// Forensic export
	r = d.Execute(Request{Op: OpLugalugga})
	if !r.OK {
		t.Fatalf("LUGALUGGA: %s", r.Error)
	}

	// Deactivate
	r = d.Execute(Request{Op: OpDumuduku})
	if !r.OK {
		t.Fatalf("DUMUDUKU: %s", r.Error)
	}

	// Double deactivate fails
	r = d.Execute(Request{Op: OpDumuduku})
	if r.OK {
		t.Error("deactivate when inactive should fail")
	}
}

func TestIrkingu(t *testing.T) {
	d := makeDisp()
	d.Execute(Request{Op: OpAranunna})
	r := d.Execute(Request{Op: OpIrkingu})
	if !r.OK {
		t.Fatalf("IRKINGU: %s", r.Error)
	}
	if d.turtleActive {
		t.Error("trap should be inactive after IRKINGU")
	}
}

// ---- System (41-50) ----

func TestKinmaEsiskur(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpKinma})
	if !r.OK {
		t.Fatalf("KINMA: %s", r.Error)
	}
	if !d.paused {
		t.Error("should be paused")
	}

	r = d.Execute(Request{Op: OpEsiskur})
	if !r.OK {
		t.Fatalf("ESISKUR: %s", r.Error)
	}
	if d.paused {
		t.Error("should be resumed")
	}
}

func TestGibil(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpGibil})
	if !r.OK {
		t.Fatalf("GIBIL: %s", r.Error)
	}
}

func TestAddu(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpAddu})
	if !r.OK {
		t.Fatalf("ADDU: %s", r.Error)
	}
}

func TestAsharu(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpAsharu})
	if !r.OK {
		t.Fatalf("ASHARU: %s", r.Error)
	}
}

func TestEnbilululEpadun(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpEnbilululEpadun})
	if !r.OK {
		t.Fatalf("ENBILULU-EPADUN: %s", r.Error)
	}
}

func TestRevival(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpRevival})
	if r.OK {
		t.Error("REVIVAL should always fail (death is final)")
	}
}

func TestSirsirMe(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpSirsirMe})
	if !r.OK {
		t.Fatalf("SIRSIR-ME: %s", r.Error)
	}
}

func TestGil(t *testing.T) {
	d := makeDisp()
	r := d.Execute(Request{Op: OpGil})
	if !r.OK {
		t.Fatalf("GIL: %s", r.Error)
	}
}
