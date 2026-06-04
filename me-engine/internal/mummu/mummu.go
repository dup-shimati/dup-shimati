// Package mummu implements a lightweight ML surrogate for fast destiny
// pre-filtering during Tiamat exploration.
//
// Named after Mummu, the vizier of Apsu - the advisor who provides
// quick counsel before the full deliberation of the gods.
//
// ## Architecture
//
// A small feedforward neural network (3 layers, ~2K parameters):
//   Input:  24 ME values (normalized to [0,1])
//   Hidden: 32 neurons (ReLU)
//   Hidden: 16 neurons (ReLU)
//   Output: viability score [0,1] + annuna_pass probability [0,1]
//
// ## Training
//
// Trained on accumulated (config, destiny) pairs from the WAL.
// Retrained periodically (every N destiny computations or on Crystal).
//
// ## Usage
//
// During Tiamat exploration, MUMMU pre-filters candidates:
//   1. Compute MUMMU prediction (~10us)
//   2. If predicted viability < threshold, reject immediately
//   3. Only run full destiny computation on promising candidates
//   4. This saves ~90% of Kotlin destiny calls
package mummu

import (
	"math"
	"math/rand"
	"sync"
)

// Model is a small feedforward neural network for destiny prediction.
type Model struct {
	mu sync.RWMutex

	// Network architecture.
	inputSize  int
	hiddenSize int
	outputSize int

	// Weights and biases.
	w1 [][]float64 // input -> hidden1 (hiddenSize x inputSize)
	b1 []float64   // hidden1 bias
	w2 [][]float64 // hidden1 -> hidden2 (outputSize x hiddenSize)
	b2 []float64   // hidden2 bias
	w3 [][]float64 // hidden2 -> output (2 x outputSize)
	b3 []float64   // output bias

	// Training statistics.
	TrainedOn    int     // Number of samples trained on.
	TrainLoss    float64 // Last training loss.
	Accuracy     float64 // Binary accuracy on validation set.
	LastRetrain  int64   // Unix timestamp of last retrain.
}

// NewModel creates an untrained surrogate with random weights.
func NewModel(inputSize int) *Model {
	hidden := 32
	hidden2 := 16
	outputSize := 2 // viability + annuna_pass

	m := &Model{
		inputSize:  inputSize,
		hiddenSize: hidden,
		outputSize: hidden2,
		w1:         randomMatrix(hidden, inputSize),
		b1:         make([]float64, hidden),
		w2:         randomMatrix(hidden2, hidden),
		b2:         make([]float64, hidden2),
		w3:         randomMatrix(outputSize, hidden2),
		b3:         make([]float64, outputSize),
	}
	return m
}

// Predict runs a forward pass and returns (viability, annuna_probability).
// This is the fast path (~10us) used during Tiamat exploration.
func (m *Model) Predict(input []float64) (viability float64, annunaProb float64) {
	m.mu.RLock()
	defer m.mu.RUnlock()

	if len(input) != m.inputSize {
		return 0, 0
	}

	// Layer 1: input -> hidden1 (ReLU)
	h1 := make([]float64, len(m.w1))
	for i, row := range m.w1 {
		sum := m.b1[i]
		for j, w := range row {
			if j < len(input) {
				sum += w * input[j]
			}
		}
		h1[i] = relu(sum)
	}

	// Layer 2: hidden1 -> hidden2 (ReLU)
	h2 := make([]float64, len(m.w2))
	for i, row := range m.w2 {
		sum := m.b2[i]
		for j, w := range row {
			if j < len(h1) {
				sum += w * h1[j]
			}
		}
		h2[i] = relu(sum)
	}

	// Layer 3: hidden2 -> output (sigmoid)
	out := make([]float64, len(m.w3))
	for i, row := range m.w3 {
		sum := m.b3[i]
		for j, w := range row {
			if j < len(h2) {
				sum += w * h2[j]
			}
		}
		out[i] = sigmoid(sum)
	}

	if len(out) >= 2 {
		return out[0], out[1]
	}
	return 0, 0
}

// TrainingSample is a single (input, target) pair for training.
type TrainingSample struct {
	Input      []float64 // Normalized ME values.
	Viability  float64   // Target viability [0,1].
	AnnunaPass bool      // Target annuna judgment.
}

// Train performs mini-batch gradient descent on the given samples.
// Returns the final training loss.
//
// This is a simplified training loop. In production, use a proper
// ML framework (ONNX Runtime, TensorFlow Lite) for efficiency.
func (m *Model) Train(samples []TrainingSample, epochs int, learningRate float64) float64 {
	m.mu.Lock()
	defer m.mu.Unlock()

	if len(samples) == 0 {
		return 0
	}

	var loss float64

	for epoch := 0; epoch < epochs; epoch++ {
		loss = 0
		for _, s := range samples {
			// Forward pass
			h1 := make([]float64, len(m.w1))
			for i, row := range m.w1 {
				sum := m.b1[i]
				for j, w := range row {
					if j < len(s.Input) {
						sum += w * s.Input[j]
					}
				}
				h1[i] = relu(sum)
			}

			h2 := make([]float64, len(m.w2))
			for i, row := range m.w2 {
				sum := m.b2[i]
				for j, w := range row {
					if j < len(h1) {
						sum += w * h1[j]
					}
				}
				h2[i] = relu(sum)
			}

			out := make([]float64, len(m.w3))
			for i, row := range m.w3 {
				sum := m.b3[i]
				for j, w := range row {
					if j < len(h2) {
						sum += w * h2[j]
					}
				}
				out[i] = sigmoid(sum)
			}

			// Compute loss (MSE)
			target0 := s.Viability
			target1 := 0.0
			if s.AnnunaPass {
				target1 = 1.0
			}
			if len(out) >= 2 {
				loss += (out[0]-target0)*(out[0]-target0) + (out[1]-target1)*(out[1]-target1)
			}

			// Backward pass: output layer gradients
			if len(out) >= 2 {
				dOut := []float64{
					2 * (out[0] - target0) * sigmoidDeriv(out[0]),
					2 * (out[1] - target1) * sigmoidDeriv(out[1]),
				}

				// Update w3 and b3
				for i := range m.w3 {
					for j := range m.w3[i] {
						if j < len(h2) {
							m.w3[i][j] -= learningRate * dOut[i] * h2[j]
						}
					}
					m.b3[i] -= learningRate * dOut[i]
				}

				// Propagate to hidden2
				dH2 := make([]float64, len(h2))
				for j := range dH2 {
					for i := range m.w3 {
						if j < len(m.w3[i]) {
							dH2[j] += dOut[i] * m.w3[i][j]
						}
					}
					if h2[j] <= 0 {
						dH2[j] = 0 // ReLU derivative
					}
				}

				// Update w2 and b2
				for i := range m.w2 {
					for j := range m.w2[i] {
						if j < len(h1) && i < len(dH2) {
							m.w2[i][j] -= learningRate * dH2[i] * h1[j]
						}
					}
					if i < len(dH2) {
						m.b2[i] -= learningRate * dH2[i]
					}
				}

				// Propagate to hidden1
				dH1 := make([]float64, len(h1))
				for j := range dH1 {
					for i := range m.w2 {
						if j < len(m.w2[i]) && i < len(dH2) {
							dH1[j] += dH2[i] * m.w2[i][j]
						}
					}
					if h1[j] <= 0 {
						dH1[j] = 0 // ReLU derivative
					}
				}

				// Update w1 and b1
				for i := range m.w1 {
					for j := range m.w1[i] {
						if j < len(s.Input) && i < len(dH1) {
							m.w1[i][j] -= learningRate * dH1[i] * s.Input[j]
						}
					}
					if i < len(dH1) {
						m.b1[i] -= learningRate * dH1[i]
					}
				}
			}
		}

		loss /= float64(len(samples))
	}

	m.TrainedOn += len(samples)
	m.TrainLoss = loss
	return loss
}

// ShouldFilter returns true if the candidate should be rejected
// without running the full destiny computation.
func (m *Model) ShouldFilter(input []float64, threshold float64) bool {
	viability, _ := m.Predict(input)
	return viability < threshold
}

// --- Utility functions ---

func relu(x float64) float64 {
	if x > 0 {
		return x
	}
	return 0
}

func sigmoid(x float64) float64 {
	return 1.0 / (1.0 + math.Exp(-x))
}

func sigmoidDeriv(s float64) float64 {
	return s * (1 - s) // s is already sigmoid output
}

func randomMatrix(rows, cols int) [][]float64 {
	m := make([][]float64, rows)
	for i := range m {
		m[i] = make([]float64, cols)
		for j := range m[i] {
			// Xavier initialization
			scale := math.Sqrt(2.0 / float64(cols))
			m[i][j] = (rand.Float64()*2 - 1) * scale
		}
	}
	return m
}
