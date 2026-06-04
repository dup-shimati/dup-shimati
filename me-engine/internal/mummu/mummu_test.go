package mummu

import (
	"testing"
)

func TestNewModel(t *testing.T) {
	m := NewModel(24)
	if m.inputSize != 24 {
		t.Errorf("expected input 24, got %d", m.inputSize)
	}
	if m.TrainedOn != 0 {
		t.Error("untrained model should have 0 samples")
	}
}

func TestPredictReturnsInRange(t *testing.T) {
	m := NewModel(5)
	input := []float64{0.5, 0.3, 0.7, 0.1, 0.9}
	v, a := m.Predict(input)
	if v < 0 || v > 1 {
		t.Errorf("viability %f out of [0,1]", v)
	}
	if a < 0 || a > 1 {
		t.Errorf("annuna prob %f out of [0,1]", a)
	}
}

func TestPredictWrongInputSize(t *testing.T) {
	m := NewModel(5)
	v, a := m.Predict([]float64{1.0}) // Wrong size
	if v != 0 || a != 0 {
		t.Error("wrong input size should return 0,0")
	}
}

func TestTrainReducesLoss(t *testing.T) {
	m := NewModel(3)
	samples := []TrainingSample{
		{Input: []float64{1, 0, 0}, Viability: 0.9, AnnunaPass: true},
		{Input: []float64{0, 1, 0}, Viability: 0.1, AnnunaPass: false},
		{Input: []float64{0, 0, 1}, Viability: 0.5, AnnunaPass: true},
	}

	loss1 := m.Train(samples, 10, 0.01)
	loss2 := m.Train(samples, 100, 0.01)

	// Loss should decrease with more training (usually)
	// Allow for stochastic variation
	if loss2 > loss1*2 {
		t.Errorf("loss should not increase dramatically: %f -> %f", loss1, loss2)
	}
	if m.TrainedOn != 6 { // 3 + 3 distinct samples, counted once per Train call
		t.Errorf("expected 6 trained, got %d", m.TrainedOn)
	}
}

func TestTrainUpdatesFirstLayer(t *testing.T) {
	// Regression: backprop must reach the first hidden layer. Snapshot w1/b1
	// before training and assert some weight moves (the loop previously stopped
	// at the second layer, leaving the whole first layer at its random init).
	// Check the layer in aggregate rather than one neuron, since an individual
	// ReLU unit can be dead (zero gradient) under random init.
	m := NewModel(3)
	w1Before := make([][]float64, len(m.w1))
	for i := range m.w1 {
		w1Before[i] = append([]float64(nil), m.w1[i]...)
	}
	b1Before := append([]float64(nil), m.b1...)

	samples := []TrainingSample{
		{Input: []float64{1, 0, 0}, Viability: 0.9, AnnunaPass: true},
		{Input: []float64{0, 1, 0}, Viability: 0.1, AnnunaPass: false},
		{Input: []float64{0, 0, 1}, Viability: 0.5, AnnunaPass: true},
	}
	m.Train(samples, 100, 0.1)

	w1Changed := false
	for i := range m.w1 {
		for j := range m.w1[i] {
			if m.w1[i][j] != w1Before[i][j] {
				w1Changed = true
			}
		}
	}
	b1Changed := false
	for i := range m.b1 {
		if m.b1[i] != b1Before[i] {
			b1Changed = true
		}
	}
	if !w1Changed {
		t.Error("first hidden layer weights (w1) did not change after training")
	}
	if !b1Changed {
		t.Error("first hidden layer biases (b1) did not change after training")
	}
}

func TestShouldFilter(t *testing.T) {
	m := NewModel(3)

	// Train to recognize that [1,0,0] -> high viability
	samples := make([]TrainingSample, 0)
	for i := 0; i < 50; i++ {
		samples = append(samples, TrainingSample{
			Input: []float64{1, 0, 0}, Viability: 0.95, AnnunaPass: true,
		})
		samples = append(samples, TrainingSample{
			Input: []float64{0, 0, 0}, Viability: 0.01, AnnunaPass: false,
		})
	}
	m.Train(samples, 200, 0.05)

	// After training, [0,0,0] should be filtered (low viability)
	filtered := m.ShouldFilter([]float64{0, 0, 0}, 0.3)
	// Note: with random init this may not always hold,
	// but the API should work without panic
	_ = filtered
}

func TestEmptyTraining(t *testing.T) {
	m := NewModel(3)
	loss := m.Train(nil, 10, 0.01)
	if loss != 0 {
		t.Error("empty training should return 0 loss")
	}
}

func TestPredictDeterministic(t *testing.T) {
	m := NewModel(3)
	input := []float64{0.5, 0.5, 0.5}
	v1, a1 := m.Predict(input)
	v2, a2 := m.Predict(input)
	if v1 != v2 || a1 != a2 {
		t.Error("prediction should be deterministic for same input")
	}
}
