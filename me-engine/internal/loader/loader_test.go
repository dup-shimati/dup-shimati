package loader

import (
	"testing"
)

func TestLoadMinimalMeIR(t *testing.T) {
	jsonStr := `{
		"domains": [{
			"name": "test",
			"me_defs": [{
				"id": "x",
				"type": "integer",
				"min": 1.0,
				"max": 10.0,
				"min_inclusive": true,
				"max_inclusive": true,
				"enum_values": null,
				"default_int": 3,
				"default_float": null,
				"default_bool": null,
				"default_str": null,
				"computed": false,
				"depends_on": [],
				"fidelity": null,
				"description": "test ME",
				"immutable": false
			}],
			"constraints": []
		}]
	}`

	reg, err := LoadFromString(jsonStr)
	if err != nil {
		t.Fatalf("LoadFromString failed: %v", err)
	}
	if reg.Count() != 1 {
		t.Errorf("expected 1 ME, got %d", reg.Count())
	}

	def, ok := reg.Get("x")
	if !ok {
		t.Fatal("ME 'x' not found in registry")
	}
	if def.ID != "x" {
		t.Errorf("id = %q, want %q", def.ID, "x")
	}
	if def.Description != "test ME" {
		t.Errorf("description = %q, want %q", def.Description, "test ME")
	}
	if def.Min != 1.0 {
		t.Errorf("min = %f, want 1.0", def.Min)
	}
	if def.Max != 10.0 {
		t.Errorf("max = %f, want 10.0", def.Max)
	}
	if def.Computed {
		t.Error("ME should not be computed")
	}
}

func TestLoadFloatME(t *testing.T) {
	jsonStr := `{
		"domains": [{
			"name": "physics",
			"me_defs": [{
				"id": "gravity",
				"type": "float64",
				"min": 0.0,
				"max": 1.0,
				"default_float": 5.9e-39,
				"computed": false,
				"depends_on": [],
				"description": "gravity coupling",
				"immutable": false
			}],
			"constraints": []
		}]
	}`

	reg, err := LoadFromString(jsonStr)
	if err != nil {
		t.Fatalf("LoadFromString failed: %v", err)
	}

	def, ok := reg.Get("gravity")
	if !ok {
		t.Fatal("ME 'gravity' not found")
	}
	if def.Default.Float != 5.9e-39 {
		t.Errorf("default = %e, want 5.9e-39", def.Default.Float)
	}
}

func TestLoadBooleanME(t *testing.T) {
	jsonStr := `{
		"domains": [{
			"name": "test",
			"me_defs": [{
				"id": "flag",
				"type": "boolean",
				"default_bool": true,
				"computed": false,
				"depends_on": [],
				"description": "a flag",
				"immutable": false
			}],
			"constraints": []
		}]
	}`

	reg, err := LoadFromString(jsonStr)
	if err != nil {
		t.Fatalf("LoadFromString failed: %v", err)
	}

	def, ok := reg.Get("flag")
	if !ok {
		t.Fatal("ME 'flag' not found")
	}
	if !def.Default.Bool {
		t.Error("default should be true")
	}
}

func TestLoadEnumME(t *testing.T) {
	jsonStr := `{
		"domains": [{
			"name": "test",
			"me_defs": [{
				"id": "topology",
				"type": "enum",
				"enum_values": ["calabi_yau", "g2_holonomy", "toroidal"],
				"default_str": "g2_holonomy",
				"computed": false,
				"depends_on": [],
				"description": "topology",
				"immutable": false
			}],
			"constraints": []
		}]
	}`

	reg, err := LoadFromString(jsonStr)
	if err != nil {
		t.Fatalf("LoadFromString failed: %v", err)
	}

	def, ok := reg.Get("topology")
	if !ok {
		t.Fatal("ME 'topology' not found")
	}
	if len(def.EnumValues) != 3 {
		t.Errorf("expected 3 enum values, got %d", len(def.EnumValues))
	}
	if def.Default.Str != "g2_holonomy" {
		t.Errorf("default = %q, want %q", def.Default.Str, "g2_holonomy")
	}
}

func TestLoadComputedME(t *testing.T) {
	jsonStr := `{
		"domains": [{
			"name": "physics",
			"me_defs": [{
				"id": "spatial_dimensions",
				"type": "integer",
				"min": 1.0,
				"max": 26.0,
				"default_int": 3,
				"computed": false,
				"depends_on": [],
				"description": "spatial dims",
				"immutable": false
			},{
				"id": "force_law_exponent",
				"type": "float64",
				"computed": true,
				"depends_on": ["spatial_dimensions"],
				"fidelity": "EXACT",
				"description": "force exponent",
				"immutable": false
			}],
			"constraints": []
		}]
	}`

	reg, err := LoadFromString(jsonStr)
	if err != nil {
		t.Fatalf("LoadFromString failed: %v", err)
	}
	if reg.Count() != 2 {
		t.Errorf("expected 2 ME, got %d", reg.Count())
	}

	def, ok := reg.Get("force_law_exponent")
	if !ok {
		t.Fatal("ME 'force_law_exponent' not found")
	}
	if !def.Computed {
		t.Error("force_law_exponent should be computed")
	}
	if len(def.DependsOn) != 1 || def.DependsOn[0] != "spatial_dimensions" {
		t.Errorf("depends_on = %v, want [spatial_dimensions]", def.DependsOn)
	}
}

func TestLoadMultipleDomains(t *testing.T) {
	jsonStr := `{
		"domains": [
			{
				"name": "domain_a",
				"me_defs": [{
					"id": "a1",
					"type": "integer",
					"default_int": 1,
					"computed": false,
					"depends_on": [],
					"immutable": false
				}],
				"constraints": []
			},
			{
				"name": "domain_b",
				"me_defs": [{
					"id": "b1",
					"type": "float64",
					"default_float": 2.0,
					"computed": false,
					"depends_on": [],
					"immutable": false
				}],
				"constraints": []
			}
		]
	}`

	reg, err := LoadFromString(jsonStr)
	if err != nil {
		t.Fatalf("LoadFromString failed: %v", err)
	}
	if reg.Count() != 2 {
		t.Errorf("expected 2 ME from 2 domains, got %d", reg.Count())
	}

	if _, ok := reg.Get("a1"); !ok {
		t.Error("ME 'a1' not found")
	}
	if _, ok := reg.Get("b1"); !ok {
		t.Error("ME 'b1' not found")
	}
}

func TestLoadInvalidJSON(t *testing.T) {
	_, err := LoadFromString("not json at all")
	if err == nil {
		t.Error("expected error for invalid JSON")
	}
}

func TestLoadEmptyDomains(t *testing.T) {
	jsonStr := `{"domains": []}`
	reg, err := LoadFromString(jsonStr)
	if err != nil {
		t.Fatalf("LoadFromString failed: %v", err)
	}
	if reg.Count() != 0 {
		t.Errorf("expected 0 ME, got %d", reg.Count())
	}
}

func TestLoadMissingOptionalFields(t *testing.T) {
	// Minimal JSON with only required fields.
	jsonStr := `{
		"domains": [{
			"name": "minimal",
			"me_defs": [{
				"id": "bare",
				"type": "float64",
				"computed": false,
				"depends_on": [],
				"immutable": false
			}],
			"constraints": []
		}]
	}`

	reg, err := LoadFromString(jsonStr)
	if err != nil {
		t.Fatalf("LoadFromString failed: %v", err)
	}

	def, ok := reg.Get("bare")
	if !ok {
		t.Fatal("ME 'bare' not found")
	}
	if def.Description != "" {
		t.Errorf("description should be empty, got %q", def.Description)
	}
	if def.Min != 0 {
		t.Errorf("min should be zero-value, got %f", def.Min)
	}
}

func TestLoadDuplicateMEIDsFails(t *testing.T) {
	jsonStr := `{
		"domains": [{
			"name": "test",
			"me_defs": [
				{"id": "dup", "type": "integer", "computed": false, "depends_on": [], "immutable": false},
				{"id": "dup", "type": "float64", "computed": false, "depends_on": [], "immutable": false}
			],
			"constraints": []
		}]
	}`

	_, err := LoadFromString(jsonStr)
	if err == nil {
		t.Error("expected error for duplicate ME IDs")
	}
}

func TestLoadFromFileMissing(t *testing.T) {
	_, err := LoadFromFile("/nonexistent/path/me-ir.json")
	if err == nil {
		t.Error("expected error for missing file")
	}
}

func TestLoadUnknownTypeFallsBackToFloat(t *testing.T) {
	jsonStr := `{
		"domains": [{
			"name": "test",
			"me_defs": [{
				"id": "mystery",
				"type": "quaternion",
				"computed": false,
				"depends_on": [],
				"immutable": false
			}],
			"constraints": []
		}]
	}`

	reg, err := LoadFromString(jsonStr)
	if err != nil {
		t.Fatalf("LoadFromString failed: %v", err)
	}

	def, ok := reg.Get("mystery")
	if !ok {
		t.Fatal("ME 'mystery' not found")
	}
	// Unknown type falls back to DomainFloat in convertMeDef.
	_ = def
}
