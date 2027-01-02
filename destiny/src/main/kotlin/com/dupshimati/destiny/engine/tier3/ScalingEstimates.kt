package com.dupshimati.destiny.engine.tier3

import com.dupshimati.destiny.model.Fidelity
import com.dupshimati.destiny.model.ResolvedConfiguration
import com.dupshimati.destiny.model.TaggedValue
import kotlin.math.exp
import kotlin.math.max
import kotlin.math.sqrt

/**
 * Tier 3: Scaling law estimates with explicit uncertainty.
 *
 * These are NOT exact results. They extrapolate from known 3D physics
 * using scaling arguments. Every result carries [Fidelity.SCALING].
 *
 * The confidence decreases as the configuration departs further from
 * the known 3+1 baseline.
 */
object ScalingEstimates {

    /**
     * DNA structural stability estimate.
     *
     * DNA stability depends on:
     * - Pi-orbital stacking (quantum mechanical, sensitive to d)
     * - Hydrogen bond geometry (3D-specific)
     * - Proton tunneling rates (barrier geometry changes with d)
     *
     * In 3D: DNA is robust (score ~0.95).
     * In d > 3: molecular geometry is unstable (no atoms).
     * In d < 3: insufficient dimensions for helix structure.
     *
     * Scaling: exponential decay from d=3 baseline.
     */
    fun dnaStability(config: ResolvedConfiguration): TaggedValue<Double> {
        if (config.temporalDimensions < 1) {
            // No time, no life.
            return TaggedValue(0.0, Fidelity.SCALING)
        }
        if (config.spatialDimensions < 3) {
            // < 3D: insufficient for double helix geometry.
            return TaggedValue(0.0, Fidelity.SCALING)
        }
        if (config.spatialDimensions > 3) {
            // > 3D: atoms don't bind, so no DNA.
            return TaggedValue(0.0, Fidelity.SCALING)
        }
        // d = 3: baseline stability, modulated by coupling constants.
        // DNA stability correlates with EM coupling strength.
        val emFactor = config.emCoupling / 7.297e-3 // Normalize to standard alpha
        val score = 0.95 * emFactor.coerceIn(0.0, 1.0)
        return TaggedValue(score, Fidelity.SCALING)
    }

    /**
     * Synaptic signaling efficiency estimate.
     *
     * Neural signaling depends on:
     * - Ion channel selectivity (sub-angstrom precision, 3D geometry)
     * - Membrane potential (electrostatic, d-dependent)
     * - Neurotransmitter diffusion (Brownian motion in d dims)
     *
     * In 3D: efficient (score ~0.85).
     * In d != 3: ion channels and membranes don't form.
     *
     * Diffusion in d dimensions: mean displacement ~ t^(1/2) regardless
     * of d, but the probability of return to origin scales as d^(-1/2)
     * for d >= 3 (Polya's recurrence theorem).
     */
    fun synapticEfficiency(config: ResolvedConfiguration): TaggedValue<Double> {
        if (config.spatialDimensions != 3 || config.temporalDimensions < 1) {
            return TaggedValue(0.0, Fidelity.SCALING)
        }
        // d = 3: baseline, modulated by temporal dimension count.
        val temporalPenalty = if (config.temporalDimensions == 1) 1.0 else 0.3
        val score = 0.85 * temporalPenalty
        return TaggedValue(score, Fidelity.SCALING)
    }

    /**
     * Composite biological viability score.
     *
     * Combines DNA stability, synaptic efficiency, molecular chemistry
     * viability, and thermodynamic cost into a single [0, 1] score.
     *
     * The score is the geometric mean of components, penalized by
     * thermodynamic cost (higher cost = less viable).
     */
    fun biologicalViability(
        config: ResolvedConfiguration,
        molecularChemistry: Boolean,
        thermoCost: Double,
        dnaScore: Double,
        synapticScore: Double,
    ): TaggedValue<Double> {
        if (!molecularChemistry) {
            return TaggedValue(0.0, Fidelity.SCALING)
        }

        // Geometric mean of biological sub-scores.
        val bioMean = if (dnaScore > 0 && synapticScore > 0) {
            sqrt(dnaScore * synapticScore)
        } else {
            0.0
        }

        // Penalize by thermodynamic cost.
        val score = if (thermoCost > 0) {
            (bioMean / thermoCost).coerceIn(0.0, 1.0)
        } else {
            0.0
        }

        return TaggedValue(score, Fidelity.SCALING)
    }

    /**
     * Lifespan scaling relative to 3+1 baseline (120-150 years).
     *
     * Higher thermodynamic cost means more energy needed to sustain
     * biological processes, which shortens lifespan unless biology
     * can access alternative energy channels (compact dimensions).
     *
     * Scaling: inversely proportional to thermodynamic cost,
     * modulated by biological viability.
     */
    fun lifespanScaling(
        viability: Double,
        thermoCost: Double,
    ): TaggedValue<Double> {
        val scale = if (viability > 0 && thermoCost > 0) {
            (viability / thermoCost).coerceIn(0.0, 10.0)
        } else {
            0.0
        }
        return TaggedValue(scale, Fidelity.SCALING)
    }
}
