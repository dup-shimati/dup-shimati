package com.dupshimati.destiny

import com.dupshimati.destiny.model.CompactTopology
import com.dupshimati.destiny.model.Fidelity
import com.dupshimati.destiny.model.ResolvedConfiguration
import org.junit.jupiter.api.Test
import kotlin.test.assertEquals
import kotlin.test.assertFalse
import kotlin.test.assertTrue

class DestinyProcessorTest {

    @Test
    fun `standard 3+1 configuration passes all Annuna judges`() {
        val config = ResolvedConfiguration.standard()
        val destiny = DestinyProcessor.compute(config)

        assertTrue(destiny.allAnnunaPassed, "Standard 3+1 should pass all judges")
        assertTrue(destiny.overallViability > 0.5, "Standard config should be highly viable")
    }

    @Test
    fun `standard config has exact Tier 1 results`() {
        val config = ResolvedConfiguration.standard()
        val destiny = DestinyProcessor.compute(config)

        assertEquals(Fidelity.EXACT, destiny.orbitalStability.fidelity)
        assertEquals(Fidelity.EXACT, destiny.atomicBinding.fidelity)
        assertEquals(Fidelity.EXACT, destiny.thermodynamicCost.fidelity)
        assertEquals(Fidelity.SCALING, destiny.dnaStability.fidelity)
    }

    @Test
    fun `standard config thermodynamic cost is 1_0`() {
        val config = ResolvedConfiguration.standard()
        val destiny = DestinyProcessor.compute(config)

        assertEquals(1.0, destiny.thermodynamicCost.value, 0.001)
    }

    @Test
    fun `5D universe fails key Annuna judges`() {
        val config = ResolvedConfiguration(
            id = "5d-test",
            spatialDimensions = 5,
            temporalDimensions = 1,
            compactDimensions = 5,
            compactRadius = 1.616e-35,
            compactTopology = CompactTopology.Toroidal,
            gravityCoupling = 5.9e-39,
            emCoupling = 7.297e-3,
            strongCoupling = 0.118,
            weakCoupling = 1.166e-5,
        )
        val destiny = DestinyProcessor.compute(config)

        assertFalse(destiny.allAnnunaPassed)
        assertFalse(destiny.orbitalStability.value, "5D should not have stable orbits")
        assertFalse(destiny.atomicBinding.value, "5D should not have bound atoms")

        // Judge 2 (Physical Realizability) should fail.
        assertFalse(destiny.annunaVerdicts[1].passed)
        // Judge 3 (Structural Stability) should fail.
        assertFalse(destiny.annunaVerdicts[2].passed)
    }

    @Test
    fun `11D M-theory configuration`() {
        val config = ResolvedConfiguration(
            id = "11d-m-theory",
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
        val destiny = DestinyProcessor.compute(config)

        // Same as standard - 3 large spatial dims, 7 compact.
        assertTrue(destiny.allAnnunaPassed)
        assertEquals(2.0, destiny.forceLawExponent.value)
        assertEquals(1.0, destiny.thermodynamicCost.value, 0.001)
    }

    @Test
    fun `zero temporal dimensions fails information coherence`() {
        val config = ResolvedConfiguration(
            id = "no-time",
            spatialDimensions = 3,
            temporalDimensions = 0,
            compactDimensions = 7,
            compactRadius = 1.616e-35,
            compactTopology = CompactTopology.G2Holonomy,
            gravityCoupling = 5.9e-39,
            emCoupling = 7.297e-3,
            strongCoupling = 0.118,
            weakCoupling = 1.166e-5,
        )
        val destiny = DestinyProcessor.compute(config)

        assertFalse(destiny.allAnnunaPassed)
        // Judge 4 (Information Coherence) should fail.
        assertFalse(destiny.annunaVerdicts[3].passed, "No time = no causality")
        assertEquals(0.0, destiny.dnaStability.value)
        assertEquals(0.0, destiny.synapticEfficiency.value)
        assertEquals(0.0, destiny.biologicalViability.value)
        assertEquals(0.0, destiny.overallViability)
    }

    @Test
    fun `high dimensional cost scales linearly`() {
        val config = ResolvedConfiguration(
            id = "high-dim",
            spatialDimensions = 3,
            temporalDimensions = 1,
            compactDimensions = 17, // 20 total (3+17)
            compactRadius = 1.616e-35,
            compactTopology = CompactTopology.Toroidal,
            gravityCoupling = 5.9e-39,
            emCoupling = 7.297e-3,
            strongCoupling = 0.118,
            weakCoupling = 1.166e-5,
        )
        val destiny = DestinyProcessor.compute(config)

        // (3 + 17) / 10 = 2.0
        assertEquals(2.0, destiny.thermodynamicCost.value, 0.001)
    }

    @Test
    fun `degrees of freedom in 3D`() {
        val config = ResolvedConfiguration.standard()
        val destiny = DestinyProcessor.compute(config)

        // d=3: DOF = 3*(3+1)/2 = 6
        assertEquals(6.0, destiny.degreesOfFreedom.value, 0.001)
    }

    @Test
    fun `2D universe has limited but nonzero viability`() {
        val config = ResolvedConfiguration(
            id = "2d-flatland",
            spatialDimensions = 2,
            temporalDimensions = 1,
            compactDimensions = 0,
            compactRadius = 1.616e-35,
            compactTopology = CompactTopology.Toroidal,
            gravityCoupling = 5.9e-39,
            emCoupling = 7.297e-3,
            strongCoupling = 0.118,
            weakCoupling = 1.166e-5,
        )
        val destiny = DestinyProcessor.compute(config)

        // 2D has orbital stability and atomic binding (d <= 3).
        assertTrue(destiny.orbitalStability.value)
        assertTrue(destiny.atomicBinding.value)

        // But DNA requires d=3.
        assertEquals(0.0, destiny.dnaStability.value)

        // So biological viability is zero.
        assertEquals(0.0, destiny.biologicalViability.value)
    }

    @Test
    fun `planck bridge for standard config is approximately 0`() {
        val config = ResolvedConfiguration.standard()
        val destiny = DestinyProcessor.compute(config)

        // compact_radius = planck_length, so log10(1) = 0.
        assertEquals(0.0, destiny.planckBridgeOrders.value, 0.1)
    }

    @Test
    fun `planck bridge for biological scale compact radius`() {
        val config = ResolvedConfiguration.standard().copy(
            id = "bio-scale-compact",
            compactRadius = 2e-8, // ~20nm (synaptic cleft scale)
        )
        val destiny = DestinyProcessor.compute(config)

        // log10(2e-8 / 1.616e-35) ~ log10(1.24e27) ~ 27.
        assertTrue(destiny.planckBridgeOrders.value > 26.0)
        assertTrue(destiny.planckBridgeOrders.value < 28.0)
    }
}
