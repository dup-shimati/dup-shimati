package com.dupshimati.destiny

import com.dupshimati.destiny.engine.tier1.ExactPhysics
import com.dupshimati.destiny.engine.tier3.ScalingEstimates
import com.dupshimati.destiny.model.*
import java.util.Locale
import java.time.Instant

/**
 * The Destiny Processor (Layer 5: Nam.tar).
 *
 * Named after nam-tar (Sumerian: "to cut fate"). This module takes
 * a resolved ME configuration and computes its destiny: what kind
 * of universe it produces, whether life is viable, and how it
 * compares to the 3+1 baseline.
 *
 * Every output carries a [Fidelity] tag.
 */
object DestinyProcessor {

    /**
     * Compute the complete destiny of a configuration.
     *
     * This is the ZAHRIM operation (#21 of the 50 Named Operations).
     */
    fun compute(config: ResolvedConfiguration): Destiny {
        // --- Tier 1: Exact ---
        val orbital = ExactPhysics.orbitalStability(config)
        val atomic = ExactPhysics.atomicBinding(config)
        val stellar = ExactPhysics.stellarFormation(config)
        val molecular = ExactPhysics.molecularChemistry(config)
        val thermoCost = ExactPhysics.thermodynamicCost(config)
        val dof = ExactPhysics.degreesOfFreedom(config)
        val forceExp = ExactPhysics.forceLawExponent(config)
        val planckBridge = ExactPhysics.planckBridgeOrders(config)

        // --- Tier 3: Scaling ---
        val dna = ScalingEstimates.dnaStability(config)
        val synaptic = ScalingEstimates.synapticEfficiency(config)
        val bioViability = ScalingEstimates.biologicalViability(
            config, molecular.value, thermoCost.value, dna.value, synaptic.value
        )
        val lifespan = ScalingEstimates.lifespanScaling(
            bioViability.value, thermoCost.value
        )

        // --- Annuna Judgment ---
        val verdicts = runAnnunaJudgment(
            config, orbital.value, atomic.value, stellar.value,
            molecular.value, thermoCost.value, bioViability.value
        )
        val allPassed = verdicts.all { it.passed }

        // --- Overall Viability ---
        // Weighted composite: exact components dominate.
        val overall = computeOverallViability(
            orbital.value, atomic.value, stellar.value,
            molecular.value, bioViability.value
        )

        return Destiny(
            configurationId = config.id,
            orbitalStability = orbital,
            atomicBinding = atomic,
            stellarFormation = stellar,
            molecularChemistry = molecular,
            thermodynamicCost = thermoCost,
            degreesOfFreedom = dof,
            forceLawExponent = forceExp,
            dnaStability = dna,
            synapticEfficiency = synaptic,
            biologicalViability = bioViability,
            lifespanScaling = lifespan,
            planckBridgeOrders = planckBridge,
            annunaVerdicts = verdicts,
            allAnnunaPassed = allPassed,
            overallViability = overall,
            computedAt = Instant.now(),
        )
    }

    /**
     * Run the seven Annuna judges.
     */
    private fun runAnnunaJudgment(
        config: ResolvedConfiguration,
        orbitalStable: Boolean,
        atomicBound: Boolean,
        stellarViable: Boolean,
        molecularViable: Boolean,
        thermoCost: Double,
        bioViability: Double,
    ): List<AnnunaVerdict> = listOf(
        // Judge 1: Mathematical Consistency
        AnnunaVerdict(
            judgeId = 1,
            judgeName = "Mathematical Consistency",
            passed = config.totalDimensions >= 2,
            reason = if (config.totalDimensions >= 2) "total dimensions >= 2"
                     else "total dimensions < 2: degenerate",
        ),
        // Judge 2: Physical Realizability
        AnnunaVerdict(
            judgeId = 2,
            judgeName = "Physical Realizability",
            passed = atomicBound,
            reason = if (atomicBound) "atoms have bound states"
                     else "no bound electron states in d=${config.spatialDimensions}",
        ),
        // Judge 3: Structural Stability
        AnnunaVerdict(
            judgeId = 3,
            judgeName = "Structural Stability",
            passed = orbitalStable,
            reason = if (orbitalStable) "closed orbits exist"
                     else "no stable orbits in d=${config.spatialDimensions}",
        ),
        // Judge 4: Information Coherence
        AnnunaVerdict(
            judgeId = 4,
            judgeName = "Information Coherence",
            passed = config.temporalDimensions >= 1,
            reason = if (config.temporalDimensions >= 1) "time exists"
                     else "no temporal dimension: no causality",
        ),
        // Judge 5: Entropic Viability
        AnnunaVerdict(
            judgeId = 5,
            judgeName = "Entropic Viability",
            passed = thermoCost in 0.01..100.0,
            reason = if (thermoCost in 0.01..100.0) "thermodynamic cost within bounds"
                     else "thermodynamic cost=$thermoCost out of viable range",
        ),
        // Judge 6: Observability
        AnnunaVerdict(
            judgeId = 6,
            judgeName = "Observability",
            passed = bioViability > 0.0,
            reason = if (bioViability > 0.0) "observers can exist (viability=${"%.3f".format(Locale.ROOT, bioViability)})"
                     else "no biological viability: no observers",
        ),
        // Judge 7: Self-Consistency
        AnnunaVerdict(
            judgeId = 7,
            judgeName = "Self-Consistency",
            passed = molecularViable,
            reason = if (molecularViable) "molecular chemistry supports information processing"
                     else "no molecular chemistry: cannot describe itself",
        ),
    )

    /**
     * Compute overall viability as a weighted score.
     *
     * Binary factors (orbital, atomic, stellar, molecular) are
     * multiplied together (any false = 0). The continuous biological
     * viability score modulates the result.
     */
    private fun computeOverallViability(
        orbital: Boolean,
        atomic: Boolean,
        stellar: Boolean,
        molecular: Boolean,
        bioViability: Double,
    ): Double {
        val binaryScore = listOf(orbital, atomic, stellar, molecular)
            .map { if (it) 1.0 else 0.0 }
            .reduce { acc, v -> acc * v }

        return binaryScore * bioViability
    }
}

/**
 * Entry point for standalone execution.
 *
 * Computes the destiny of the standard 3+1 configuration
 * as a smoke test.
 */
fun main() {
    val config = ResolvedConfiguration.standard()
    val destiny = DestinyProcessor.compute(config)

    println("=== DESTINY: ${config.id} ===")
    println("Spatial dimensions:  ${config.spatialDimensions}")
    println("Temporal dimensions: ${config.temporalDimensions}")
    println("Compact dimensions:  ${config.compactDimensions}")
    println("Topology:            ${config.compactTopology}")
    println()
    println("--- Tier 1 (EXACT) ---")
    println("Orbital stability:   ${destiny.orbitalStability.value}")
    println("Atomic binding:      ${destiny.atomicBinding.value}")
    println("Stellar formation:   ${destiny.stellarFormation.value}")
    println("Molecular chemistry: ${destiny.molecularChemistry.value}")
    println("Thermodynamic cost:  ${"%.3f".format(Locale.ROOT, destiny.thermodynamicCost.value)}x")
    println("Degrees of freedom:  ${destiny.degreesOfFreedom.value}")
    println("Force law exponent:  ${destiny.forceLawExponent.value}")
    println("Planck bridge:       ${"%.1f".format(Locale.ROOT, destiny.planckBridgeOrders.value)} orders")
    println()
    println("--- Tier 3 (SCALING) ---")
    println("DNA stability:       ${"%.3f".format(Locale.ROOT, destiny.dnaStability.value)}")
    println("Synaptic efficiency: ${"%.3f".format(Locale.ROOT, destiny.synapticEfficiency.value)}")
    println("Biological viability:${"%.3f".format(Locale.ROOT, destiny.biologicalViability.value)}")
    println("Lifespan scaling:    ${"%.3f".format(Locale.ROOT, destiny.lifespanScaling.value)}x")
    println()
    println("--- ANNUNA JUDGMENT ---")
    destiny.annunaVerdicts.forEach { v ->
        val mark = if (v.passed) "PASS" else "FAIL"
        println("  Judge ${v.judgeId} (${v.judgeName}): $mark - ${v.reason}")
    }
    println()
    println("All Annuna passed:   ${destiny.allAnnunaPassed}")
    println("Overall viability:   ${"%.3f".format(Locale.ROOT, destiny.overallViability)}")
}
