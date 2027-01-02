// Package main is the Tablet of Destinies terminal user interface.
//
// It renders an interactive TUI using Bubble Tea, showing:
// - ME parameters (editable)
// - Computed destiny values
// - Gate navigator (Seven Gates of Inanna's Descent)
// - Decree log (tailing the Abzu WAL)
// - Holder status and me-lam indicator
package main

import (
	"fmt"
	"os"
	"sort"
	"strings"

	tea "github.com/charmbracelet/bubbletea"
	"github.com/charmbracelet/lipgloss"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/me"
	"github.com/dup-shimati/dup-shimati/me-engine/internal/operations"
	"github.com/dup-shimati/dup-shimati/me-engine/pkg/domain/physics"
)

// Styles.
var (
	titleStyle = lipgloss.NewStyle().
			Bold(true).
			Foreground(lipgloss.Color("229")).
			Background(lipgloss.Color("57")).
			Padding(0, 1)

	headerStyle = lipgloss.NewStyle().
			Foreground(lipgloss.Color("229")).
			Bold(true)

	meKeyStyle = lipgloss.NewStyle().
			Foreground(lipgloss.Color("39"))

	meValStyle = lipgloss.NewStyle().
			Foreground(lipgloss.Color("156"))

	computedStyle = lipgloss.NewStyle().
			Foreground(lipgloss.Color("214"))

	gateActiveStyle = lipgloss.NewStyle().
			Foreground(lipgloss.Color("196")).
			Bold(true)

	gateInactiveStyle = lipgloss.NewStyle().
				Foreground(lipgloss.Color("243"))

	fidelityExact = lipgloss.NewStyle().
			Foreground(lipgloss.Color("46"))

	fidelityScaling = lipgloss.NewStyle().
			Foreground(lipgloss.Color("214"))

	statusOK = lipgloss.NewStyle().
			Foreground(lipgloss.Color("46"))

	statusWarn = lipgloss.NewStyle().
			Foreground(lipgloss.Color("214"))

	helpStyle = lipgloss.NewStyle().
			Foreground(lipgloss.Color("243"))
)

// Gate names from Inanna's Descent (the seven items stripped).
var gateNames = [8]string{
	"",
	"shugurra (crown)",
	"lapis beads (neck)",
	"double strand (breast)",
	"breastplate (chest)",
	"gold ring (wrist)",
	"measuring rod (hand)",
	"royal robe (body)",
}

// model is the Bubble Tea application state.
type model struct {
	registry   *me.Registry
	config     *me.Configuration
	dispatcher *operations.Dispatcher

	gatePos    int      // Current gate level (1-7).
	cursor     int      // Selected ME index.
	meIDs      []string // Sorted ME IDs for display.
	decreeLog  []string // Recent decree log entries.
	melamValue float64  // Current me-lam index (simulated).
	width      int      // Terminal width.
	height     int      // Terminal height.
	quitting   bool
}

func initialModel() model {
	// Initialize the ME registry.
	reg := me.NewRegistry()
	_ = physics.RegisterAll(reg)

	// Create baseline 3+1 configuration.
	cfg := me.NewConfiguration("baseline-3d")
	cfg.Set("spatial_dimensions", me.IntVal(3))
	cfg.Set("temporal_dimensions", me.IntVal(1))
	cfg.Set("compact_dimensions", me.IntVal(7))
	cfg.Set("compact_radius_meters", me.FloatVal(1.616e-35))
	cfg.Set("compact_topology", me.EnumVal("g2_holonomy"))
	cfg.Set("gravity_coupling", me.FloatVal(5.9e-39))
	cfg.Set("em_coupling", me.FloatVal(7.297e-3))
	cfg.Set("strong_coupling", me.FloatVal(0.118))
	cfg.Set("weak_coupling", me.FloatVal(1.166e-5))

	// Evaluate.
	me.Evaluate(reg, cfg)

	// Build sorted ME list.
	ids := reg.IDs()
	sort.Strings(ids)

	disp := operations.NewDispatcher(reg, cfg)

	return model{
		registry:   reg,
		config:     cfg,
		dispatcher: disp,
		gatePos:    1,
		cursor:     0,
		meIDs:      ids,
		decreeLog:  []string{"[INIT] Tablet initialized with 3+1 baseline"},
		melamValue: 0.55,
		width:      80,
		height:     40,
	}
}

func (m model) Init() tea.Cmd {
	return nil
}

func (m model) Update(msg tea.Msg) (tea.Model, tea.Cmd) {
	switch msg := msg.(type) {
	case tea.KeyMsg:
		switch msg.String() {
		case "q", "ctrl+c":
			m.quitting = true
			return m, tea.Quit

		case "up", "k":
			if m.cursor > 0 {
				m.cursor--
			}
		case "down", "j":
			if m.cursor < len(m.meIDs)-1 {
				m.cursor++
			}

		case "+", "=":
			m.incrementME(1)
		case "-":
			m.incrementME(-1)

		case "[":
			// Descend gate (ASARE).
			resp := m.dispatcher.Execute(operations.Request{Op: operations.OpAsare})
			if resp.OK && resp.GateView != nil {
				m.gatePos = resp.GateView.Level
				m.decreeLog = append(m.decreeLog,
					fmt.Sprintf("[ASARE] Descended to Gate %d: %s", m.gatePos, gateNames[m.gatePos]))
			}
		case "]":
			// Ascend gate (NEBERU).
			resp := m.dispatcher.Execute(operations.Request{Op: operations.OpNeberu})
			if resp.OK && resp.GateView != nil {
				m.gatePos = resp.GateView.Level
				m.decreeLog = append(m.decreeLog,
					fmt.Sprintf("[NEBERU] Ascended to Gate %d: %s", m.gatePos, gateNames[m.gatePos]))
			}

		case "e":
			// Re-evaluate all computed ME.
			n, _ := me.Evaluate(m.registry, m.config)
			m.decreeLog = append(m.decreeLog,
				fmt.Sprintf("[EVAL] Re-evaluated %d computed ME", n))

		case "h":
			// Health check (ADDU).
			resp := m.dispatcher.Execute(operations.Request{Op: operations.OpAddu})
			m.decreeLog = append(m.decreeLog, fmt.Sprintf("[ADDU] %s", resp.Error))
		}

	case tea.WindowSizeMsg:
		m.width = msg.Width
		m.height = msg.Height
	}

	return m, nil
}

// incrementME adjusts the currently selected ME value.
func (m *model) incrementME(delta int) {
	if m.cursor >= len(m.meIDs) {
		return
	}
	meID := m.meIDs[m.cursor]
	def, ok := m.registry.Get(meID)
	if !ok || def.Computed {
		return
	}

	val, ok := m.config.Get(meID)
	if !ok {
		return
	}

	var newVal me.Value
	switch val.Kind {
	case me.DomainInteger:
		newV := val.Int + int64(delta)
		if float64(newV) >= def.Min && float64(newV) <= def.Max {
			newVal = me.IntVal(newV)
		} else {
			return
		}
	case me.DomainFloat:
		step := (def.Max - def.Min) * 0.05 // 5% step
		newV := val.Float + float64(delta)*step
		if newV >= def.Min && newV <= def.Max {
			newVal = me.FloatVal(newV)
		} else {
			return
		}
	default:
		return
	}

	resp := m.dispatcher.Execute(operations.Request{
		Op:    operations.OpAsaru,
		MeID:  meID,
		Value: &newVal,
	})

	if resp.OK {
		m.decreeLog = append(m.decreeLog,
			fmt.Sprintf("[ASARU] %s = %s", meID, newVal.String()))
	}
}

func (m model) View() string {
	if m.quitting {
		return "The Tablet rests.\n"
	}

	var b strings.Builder

	// Separator width tracks the terminal width (clamped) so it does not wrap
	// on a narrow terminal or run short on a wide one. m.width is updated by
	// tea.WindowSizeMsg.
	sepWidth := m.width
	if sepWidth < 20 {
		sepWidth = 20
	} else if sepWidth > 100 {
		sepWidth = 100
	}
	sep := strings.Repeat("-", sepWidth)

	// Title bar.
	title := titleStyle.Render(" DUP SHIMATI - Tablet of Destinies ")
	melamStr := fmt.Sprintf(" Me-lam: %.2f ", m.melamValue)
	if m.melamValue >= 0.4 && m.melamValue <= 0.7 {
		melamStr = statusOK.Render(melamStr)
	} else {
		melamStr = statusWarn.Render(melamStr)
	}
	gateStr := fmt.Sprintf(" Gate: %d/7 ", m.gatePos)
	b.WriteString(title + "  " + melamStr + "  " + gateStr + "\n\n")

	// Gate navigator.
	b.WriteString(headerStyle.Render("Seven Gates:") + " ")
	for g := 1; g <= 7; g++ {
		label := fmt.Sprintf("%d", g)
		if g == m.gatePos {
			b.WriteString(gateActiveStyle.Render("[" + label + "]"))
		} else {
			b.WriteString(gateInactiveStyle.Render(" " + label + " "))
		}
	}
	b.WriteString("  " + gateInactiveStyle.Render(gateNames[m.gatePos]))
	b.WriteString("\n\n")

	// Get gate view to know what's visible.
	gateResp := m.dispatcher.Execute(operations.Request{
		Op:        operations.OpNamtillaku,
		GateLevel: m.gatePos,
	})

	visible := make(map[string]bool)
	if gateResp.GateView != nil {
		for meID := range gateResp.GateView.Visible {
			visible[meID] = true
		}
	}

	// ME parameters and computed values.
	b.WriteString(headerStyle.Render("ME Parameters") + "\n")
	b.WriteString(sep + "\n")

	for i, meID := range m.meIDs {
		if !visible[meID] {
			continue // Hidden at current gate level.
		}

		def, _ := m.registry.Get(meID)
		val, _ := m.config.Get(meID)

		// Cursor indicator.
		cursor := "  "
		if i == m.cursor {
			cursor = "> "
		}

		// Format based on computed vs editable.
		var line string
		if def != nil && def.Computed {
			fidStr := ""
			if fid, ok := m.config.Fidelities[meID]; ok {
				switch fid {
				case me.FidelityExact:
					fidStr = fidelityExact.Render(" [EXACT]")
				case me.FidelityScaling:
					fidStr = fidelityScaling.Render(" [SCALING]")
				}
			}
			line = fmt.Sprintf("%s%s = %s%s",
				cursor,
				computedStyle.Render(fmt.Sprintf("%-25s", meID)),
				computedStyle.Render(val.String()),
				fidStr)
		} else {
			line = fmt.Sprintf("%s%s = %s",
				cursor,
				meKeyStyle.Render(fmt.Sprintf("%-25s", meID)),
				meValStyle.Render(val.String()))
		}
		b.WriteString(line + "\n")
	}

	// Stripped ME count.
	if gateResp.GateView != nil && len(gateResp.GateView.Stripped) > 0 {
		b.WriteString(gateInactiveStyle.Render(
			fmt.Sprintf("\n  (%d ME stripped at this gate level)\n",
				len(gateResp.GateView.Stripped))))
	}

	for _, v := range m.registry.Violations(m.config) {
		b.WriteString(statusWarn.Render("  [WARN] "+v.String()) + "\n")
	}

	b.WriteString("\n")

	// Decree log (last 5 entries).
	b.WriteString(headerStyle.Render("Decree Log") + "\n")
	b.WriteString(sep + "\n")
	logStart := max(len(m.decreeLog)-5, 0)
	for _, entry := range m.decreeLog[logStart:] {
		b.WriteString(gateInactiveStyle.Render("  "+entry) + "\n")
	}

	b.WriteString("\n")

	// Help.
	b.WriteString(helpStyle.Render(
		"j/k: select ME  +/-: adjust value  [/]: descend/ascend gate  e: evaluate  h: health  q: quit"))
	b.WriteString("\n")

	return b.String()
}

func main() {
	p := tea.NewProgram(initialModel(), tea.WithAltScreen())
	if _, err := p.Run(); err != nil {
		fmt.Fprintf(os.Stderr, "Error: %v\n", err)
		os.Exit(1)
	}
}
