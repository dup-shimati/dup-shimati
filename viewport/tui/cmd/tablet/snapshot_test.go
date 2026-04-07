package main

import (
	"strings"
	"testing"

	tea "github.com/charmbracelet/bubbletea"
)

func TestInitialModelDefaults(t *testing.T) {
	m := initialModel()

	if m.gatePos != 1 {
		t.Errorf("expected gatePos=1, got %d", m.gatePos)
	}
	if m.cursor != 0 {
		t.Errorf("expected cursor=0, got %d", m.cursor)
	}
	if len(m.meIDs) == 0 {
		t.Error("expected non-empty ME list")
	}
	if m.registry == nil {
		t.Error("expected non-nil registry")
	}
	if m.config == nil {
		t.Error("expected non-nil config")
	}
	if m.dispatcher == nil {
		t.Error("expected non-nil dispatcher")
	}
	if m.melamValue != 0.55 {
		t.Errorf("expected melamValue=0.55, got %f", m.melamValue)
	}
	if len(m.decreeLog) != 1 {
		t.Errorf("expected 1 decree log entry, got %d", len(m.decreeLog))
	}
	if m.quitting {
		t.Error("should not be quitting initially")
	}
}

func TestViewContainsSections(t *testing.T) {
	m := initialModel()
	output := m.View()

	sections := []string{
		"DUP SHIMATI",
		"Me-lam:",
		"Gate:",
		"Seven Gates:",
		"ME Parameters",
		"Decree Log",
		"j/k: select ME",
	}

	for _, section := range sections {
		if !strings.Contains(output, section) {
			t.Errorf("View() missing section: %q", section)
		}
	}
}

func TestViewQuitMessage(t *testing.T) {
	m := initialModel()
	m.quitting = true
	output := m.View()
	if !strings.Contains(output, "The Tablet rests.") {
		t.Errorf("expected quit message, got: %s", output)
	}
}

func TestUpdateQuit(t *testing.T) {
	m := initialModel()
	updated, cmd := m.Update(tea.KeyMsg{Type: tea.KeyRunes, Runes: []rune{'q'}})
	if cmd == nil {
		t.Error("expected quit command")
	}
	um := updated.(model)
	if !um.quitting {
		t.Error("expected quitting=true after q")
	}
}

func TestUpdateCursorMovement(t *testing.T) {
	m := initialModel()

	// Move down.
	updated, _ := m.Update(tea.KeyMsg{Type: tea.KeyRunes, Runes: []rune{'j'}})
	um := updated.(model)
	if um.cursor != 1 {
		t.Errorf("expected cursor=1 after j, got %d", um.cursor)
	}

	// Move back up.
	updated, _ = um.Update(tea.KeyMsg{Type: tea.KeyRunes, Runes: []rune{'k'}})
	um = updated.(model)
	if um.cursor != 0 {
		t.Errorf("expected cursor=0 after k, got %d", um.cursor)
	}

	// Can't go above 0.
	updated, _ = um.Update(tea.KeyMsg{Type: tea.KeyRunes, Runes: []rune{'k'}})
	um = updated.(model)
	if um.cursor != 0 {
		t.Errorf("expected cursor=0 at top, got %d", um.cursor)
	}
}

func TestUpdateGateTraversal(t *testing.T) {
	m := initialModel()
	initialLogLen := len(m.decreeLog)

	// Descend gate.
	updated, _ := m.Update(tea.KeyMsg{Type: tea.KeyRunes, Runes: []rune{'['}})
	um := updated.(model)

	// Ascend gate.
	updated, _ = um.Update(tea.KeyMsg{Type: tea.KeyRunes, Runes: []rune{']'}})
	um = updated.(model)

	if len(um.decreeLog) <= initialLogLen {
		t.Error("expected decree log entries from gate traversal")
	}
}

func TestUpdateEvaluate(t *testing.T) {
	m := initialModel()
	initialLogLen := len(m.decreeLog)

	updated, _ := m.Update(tea.KeyMsg{Type: tea.KeyRunes, Runes: []rune{'e'}})
	um := updated.(model)
	if len(um.decreeLog) != initialLogLen+1 {
		t.Errorf("expected %d decree log entries, got %d", initialLogLen+1, len(um.decreeLog))
	}
	last := um.decreeLog[len(um.decreeLog)-1]
	if !strings.Contains(last, "[EVAL]") {
		t.Errorf("expected EVAL entry in decree log, got: %s", last)
	}
}

func TestUpdateIncrementME(t *testing.T) {
	m := initialModel()
	initialLogLen := len(m.decreeLog)

	updated, _ := m.Update(tea.KeyMsg{Type: tea.KeyRunes, Runes: []rune{'+'}})
	um := updated.(model)

	// If the first ME is editable and within range, a decree should be logged.
	if len(um.decreeLog) > initialLogLen {
		last := um.decreeLog[len(um.decreeLog)-1]
		if !strings.Contains(last, "[ASARU]") {
			t.Errorf("expected ASARU entry in decree log, got: %s", last)
		}
	}
}

func TestUpdateWindowSize(t *testing.T) {
	m := initialModel()
	updated, _ := m.Update(tea.WindowSizeMsg{Width: 120, Height: 50})
	um := updated.(model)
	if um.width != 120 || um.height != 50 {
		t.Errorf("expected 120x50, got %dx%d", um.width, um.height)
	}
}

func TestViewStability(t *testing.T) {
	m := initialModel()
	output := m.View()
	if len(output) == 0 {
		t.Error("View() should produce non-empty output")
	}

	// Mutate model through various operations and verify View() doesn't panic.
	m2, _ := m.Update(tea.KeyMsg{Type: tea.KeyRunes, Runes: []rune{'j'}})
	m3, _ := m2.Update(tea.KeyMsg{Type: tea.KeyRunes, Runes: []rune{'+'}})
	m4, _ := m3.Update(tea.KeyMsg{Type: tea.KeyRunes, Runes: []rune{'['}})
	m5, _ := m4.Update(tea.KeyMsg{Type: tea.KeyRunes, Runes: []rune{'e'}})

	output = m5.(model).View()
	if len(output) == 0 {
		t.Error("View() should produce non-empty output after mutations")
	}
}

func TestSnapshotConsistency(t *testing.T) {
	m := initialModel()
	v1 := m.View()
	v2 := m.View()
	if v1 != v2 {
		t.Error("View() should be deterministic for identical state")
	}
}

func TestInitialMEListSorted(t *testing.T) {
	m := initialModel()
	for i := 1; i < len(m.meIDs); i++ {
		if m.meIDs[i] < m.meIDs[i-1] {
			t.Errorf("ME list not sorted: %s before %s", m.meIDs[i-1], m.meIDs[i])
		}
	}
}

func TestUpdateHealthCheck(t *testing.T) {
	m := initialModel()
	initialLogLen := len(m.decreeLog)

	updated, _ := m.Update(tea.KeyMsg{Type: tea.KeyRunes, Runes: []rune{'h'}})
	um := updated.(model)
	if len(um.decreeLog) != initialLogLen+1 {
		t.Errorf("expected %d decree log entries, got %d", initialLogLen+1, len(um.decreeLog))
	}
	last := um.decreeLog[len(um.decreeLog)-1]
	if !strings.Contains(last, "[ADDU]") {
		t.Errorf("expected ADDU entry in decree log, got: %s", last)
	}
}
