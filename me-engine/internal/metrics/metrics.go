// Package metrics exports Prometheus-compatible metrics for the Tablet.
//
// Start the metrics server with:
//
//	metrics.Serve(":9090", srv)
//
// Scrape endpoint: http://localhost:9090/metrics
package metrics

import (
	"fmt"
	"net/http"
	"sync"
	"time"

	"github.com/dup-shimati/dup-shimati/me-engine/internal/server"
)

// Collector gathers metrics from the TabletServer.
type Collector struct {
	mu  sync.RWMutex
	srv *server.TabletServer

	// Counters (monotonically increasing).
	decreesTotal         uint64
	candidatesPromoted   uint64
	candidatesRejected   uint64

	// Snapshot of last health check.
	lastHealth server.HealthReport
	lastUpdate time.Time
}

// NewCollector creates a metrics collector for the given server.
func NewCollector(srv *server.TabletServer) *Collector {
	return &Collector{
		srv:        srv,
		lastUpdate: time.Now(),
	}
}

// Update refreshes the metrics snapshot.
func (c *Collector) Update() {
	c.mu.Lock()
	defer c.mu.Unlock()
	c.lastHealth = c.srv.HealthCheck()
	c.lastUpdate = time.Now()
}

// IncrementDecrees increments the decree counter.
func (c *Collector) IncrementDecrees(n uint64) {
	c.mu.Lock()
	defer c.mu.Unlock()
	c.decreesTotal += n
}

// IncrementPromoted increments the promoted candidates counter.
func (c *Collector) IncrementPromoted(n uint64) {
	c.mu.Lock()
	defer c.mu.Unlock()
	c.candidatesPromoted += n
}

// Render produces Prometheus text format output.
func (c *Collector) Render() string {
	c.mu.RLock()
	defer c.mu.RUnlock()
	h := c.lastHealth

	var b []byte
	b = appendMetric(b, "tablet_decree_total", "counter",
		"Total decrees issued", float64(h.DecreeCount))
	b = appendMetric(b, "tablet_melam_value", "gauge",
		"Current me-lam equilibrium index", h.MeLam)
	b = appendMetricLabel(b, "tablet_melam_status", "gauge",
		"Me-lam health status", 1.0, "status", h.MeLamStatus)
	b = appendMetric(b, "tablet_exploration_efficiency", "gauge",
		"Exploration efficiency (E)", h.Components.E)
	b = appendMetric(b, "tablet_discovery_rate", "gauge",
		"Discovery rate (D)", h.Components.D)
	b = appendMetric(b, "tablet_novelty_distribution", "gauge",
		"Novelty distribution (N)", h.Components.N)
	b = appendMetric(b, "tablet_convergence_signal", "gauge",
		"Convergence signal (C)", h.Components.C)
	b = appendMetric(b, "tablet_integrity_signal", "gauge",
		"Integrity signal (I)", h.Components.I)
	b = appendMetric(b, "tablet_uptime_seconds", "gauge",
		"Seconds since server start", h.Uptime.Seconds())
	b = appendMetricLabel(b, "tablet_gate_position", "gauge",
		"Current gate level", float64(h.GatePosition), "gate",
		fmt.Sprintf("%d", h.GatePosition))

	persisted := 0.0
	if h.Persisted {
		persisted = 1.0
	}
	b = appendMetric(b, "tablet_persisted", "gauge",
		"Whether WAL persistence is active", persisted)

	dead := 0.0
	if h.IsDead {
		dead = 1.0
	}
	b = appendMetric(b, "tablet_dead", "gauge",
		"Whether the Tablet is dead", dead)

	b = appendMetric(b, "tablet_candidates_promoted_total", "counter",
		"Total candidates promoted from Tiamat", float64(c.candidatesPromoted))

	return string(b)
}

func appendMetric(b []byte, name, mtype, help string, value float64) []byte {
	b = append(b, fmt.Sprintf("# HELP %s %s\n", name, help)...)
	b = append(b, fmt.Sprintf("# TYPE %s %s\n", name, mtype)...)
	b = append(b, fmt.Sprintf("%s %g\n", name, value)...)
	return b
}

func appendMetricLabel(b []byte, name, mtype, help string, value float64, label, labelVal string) []byte {
	b = append(b, fmt.Sprintf("# HELP %s %s\n", name, help)...)
	b = append(b, fmt.Sprintf("# TYPE %s %s\n", name, mtype)...)
	b = append(b, fmt.Sprintf("%s{%s=\"%s\"} %g\n", name, label, labelVal, value)...)
	return b
}

// Serve starts an HTTP server exposing /metrics and /healthz.
func Serve(addr string, srv *server.TabletServer) error {
	c := NewCollector(srv)

	http.HandleFunc("/metrics", func(w http.ResponseWriter, r *http.Request) {
		c.Update()
		w.Header().Set("Content-Type", "text/plain; version=0.0.4; charset=utf-8")
		fmt.Fprint(w, c.Render())
	})

	http.HandleFunc("/healthz", func(w http.ResponseWriter, r *http.Request) {
		h := srv.HealthCheck()
		if h.IsDead {
			w.WriteHeader(http.StatusServiceUnavailable)
			fmt.Fprintf(w, `{"status":"dead","melam":%.3f}`, h.MeLam)
		} else if h.MeLamStatus == "CRISIS" || h.MeLamStatus == "DEAD" {
			w.WriteHeader(http.StatusServiceUnavailable)
			fmt.Fprintf(w, `{"status":"%s","melam":%.3f}`, h.MeLamStatus, h.MeLam)
		} else {
			w.WriteHeader(http.StatusOK)
			fmt.Fprintf(w, `{"status":"%s","melam":%.3f,"decrees":%d}`,
				h.MeLamStatus, h.MeLam, h.DecreeCount)
		}
	})

	http.HandleFunc("/readyz", func(w http.ResponseWriter, r *http.Request) {
		w.WriteHeader(http.StatusOK)
		fmt.Fprint(w, `{"ready":true}`)
	})

	return http.ListenAndServe(addr, nil)
}
