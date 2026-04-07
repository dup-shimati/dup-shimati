package com.dupshimati.destiny.model

import java.time.Instant

/**
 * A fully resolved ME configuration to be evaluated.
 */
data class ResolvedConfiguration(
    val id: String,
    val spatialDimensions: Int,
    val temporalDimensions: Int,
    val compactDimensions: Int,
    val compactRadius: Double,           // meters
    val compactTopology: CompactTopology,
    val gravityCoupling: Double,
    val emCoupling: Double,
    val strongCoupling: Double,
    val weakCoupling: Double,
) {
    /** Total spacetime dimensionality. */
    val totalDimensions: Int get() = spatialDimensions + temporalDimensions + compactDimensions

    /** Force law exponent (Gauss's law: d-1 for d spatial dims). */
    val forceLawExponent: Double get() = (spatialDimensions - 1).toDouble()

    companion object {
        /** The standard 3+1+7 M-theory baseline. */
        fun standard() = ResolvedConfiguration(
            id = "standard-3+1",
            spatialDimensions = 3,
            temporalDimensions = 1,
            compactDimensions = 7,
            compactRadius = 1.616e-35,
            compactTopology = CompactTopology.G2Holonomy,
            gravityCoupling = 5.9e-39,
            emCoupling = 7.297e-3,
            strongCoupling = 0.118,
            weakCoupling = 1.166e-5,
        )
    }
}

/**
 * Compactification topology.
 */
sealed class CompactTopology {
    data class CalabiYau(val hodgeH11: Int = 0, val hodgeH21: Int = 0) : CompactTopology()
    data object G2Holonomy : CompactTopology()
    data class Spin7(val signature: Int = 0) : CompactTopology()
    data object Toroidal : CompactTopology()
    data class Custom(val descriptor: String) : CompactTopology()
}

/**
 * Evaluation fidelity tag. Every output carries this.
 */
enum class Fidelity {
    /** Exact closed-form analytical result. */
    EXACT,
    /** Numerical PDE solution with bounded error. */
    NUMERICAL,
    /** Scaling law with confidence interval. */
    SCALING,
    /** ML surrogate estimate (Phase 3). */
    SURROGATE;
}

/**
 * A tagged value: the result + its fidelity.
 */
data class TaggedValue<T>(val value: T, val fidelity: Fidelity)

/**
 * The computed destiny of a configuration.
 */
data class Destiny(
    val configurationId: String,

    // Tier 1: Exact
    val orbitalStability: TaggedValue<Boolean>,
    val atomicBinding: TaggedValue<Boolean>,
    val stellarFormation: TaggedValue<Boolean>,
    val molecularChemistry: TaggedValue<Boolean>,
    val thermodynamicCost: TaggedValue<Double>,
    val degreesOfFreedom: TaggedValue<Double>,
    val forceLawExponent: TaggedValue<Double>,

    // Tier 3: Scaling
    val dnaStability: TaggedValue<Double>,
    val synapticEfficiency: TaggedValue<Double>,
    val biologicalViability: TaggedValue<Double>,
    val lifespanScaling: TaggedValue<Double>,
    val planckBridgeOrders: TaggedValue<Double>,

    // Annuna judgment
    val annunaVerdicts: List<AnnunaVerdict>,
    val allAnnunaPassed: Boolean,

    // Overall
    val overallViability: Double,
    val computedAt: Instant,
)

/**
 * A single Annuna judge's verdict.
 */
data class AnnunaVerdict(
    val judgeId: Int,
    val judgeName: String,
    val passed: Boolean,
    val reason: String,
)
