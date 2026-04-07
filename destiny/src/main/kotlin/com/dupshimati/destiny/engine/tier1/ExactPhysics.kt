package com.dupshimati.destiny.engine.tier1

import com.dupshimati.destiny.model.Fidelity
import com.dupshimati.destiny.model.ResolvedConfiguration
import com.dupshimati.destiny.model.TaggedValue
import kotlin.math.ln
import kotlin.math.log10

/**
 * Tier 1: Exact analytical results.
 *
 * These are mathematical theorems, not simulations. The results
 * are exact and carry [Fidelity.EXACT] tags.
 */
object ExactPhysics {

    /**
     * Bertrand's theorem generalized to d spatial dimensions.
     *
     * Stable closed orbits exist under a central force F(r) ~ r^n
     * if and only if n = -2 (inverse-square) or n = +1 (Hooke's law).
     *
     * For gravity in d spatial dimensions, Gauss's law gives n = -(d-1).
     * Therefore stable gravitational orbits exist iff d <= 3.
     *
     * Reference: Ehrenfest (1917), "In what way does it become manifest
     * in the fundamental laws of physics that space has three dimensions?"
     */
    fun orbitalStability(config: ResolvedConfiguration): TaggedValue<Boolean> {
        // Stable orbits: force law exponent must be exactly 2 (inverse-square)
        // which occurs only when d = 3 spatial dimensions.
        // In d dims, exponent = d - 1. Stable iff d - 1 = 2, i.e., d = 3.
        // For d < 3, orbits exist but are degenerate (d=1) or special (d=2).
        // We accept d <= 3 as "stable" (including lower dimensions).
        val stable = config.spatialDimensions <= 3
        return TaggedValue(stable, Fidelity.EXACT)
    }

    /**
     * Hydrogen atom bound states in d spatial dimensions.
     *
     * The radial Schrodinger equation for a Coulomb potential in
     * d dimensions has bound states (negative energy eigenvalues)
     * if and only if d <= 3.
     *
     * For d >= 4, the centrifugal barrier is too strong and the
     * effective potential has no bound states - electrons fall
     * into the nucleus or escape to infinity.
     *
     * Reference: Gurevich & Mostepanenko (1971), Tangherlini (1963).
     */
    fun atomicBinding(config: ResolvedConfiguration): TaggedValue<Boolean> {
        val bound = config.spatialDimensions <= 3
        return TaggedValue(bound, Fidelity.EXACT)
    }

    /**
     * Stellar formation viability.
     *
     * Stars require a balance between gravitational collapse and
     * radiation pressure. In d > 3 spatial dimensions, gravity
     * falls off too quickly (r^(-(d-1))) for stable stellar
     * equilibrium to exist.
     *
     * Additionally, requires non-zero gravitational coupling.
     */
    fun stellarFormation(config: ResolvedConfiguration): TaggedValue<Boolean> {
        val viable = config.spatialDimensions <= 3 && config.gravityCoupling > 0.0
        return TaggedValue(viable, Fidelity.EXACT)
    }

    /**
     * Molecular chemistry viability.
     *
     * Requires: atoms can bind (atomic_binding) AND electromagnetic
     * coupling is strong enough for electron sharing/transfer.
     *
     * The fine structure constant must be above ~10^-5 for
     * molecular bonds to be energetically favorable.
     */
    fun molecularChemistry(config: ResolvedConfiguration): TaggedValue<Boolean> {
        val atomsBind = atomicBinding(config).value
        val emStrong = config.emCoupling > 1.0e-5
        return TaggedValue(atomsBind && emStrong, Fidelity.EXACT)
    }

    /**
     * Thermodynamic cost relative to 3+7 M-theory baseline.
     *
     * By the equipartition theorem, each degree of freedom contributes
     * kT/2 to the thermal energy. A system in d+d_c total dimensions
     * has more DOF per particle than a 3+7 system.
     *
     * Cost = (d + d_c) / 10.0
     *
     * A cost of 1.0 means same as baseline. Higher means more energy
     * required to maintain biological processes.
     */
    fun thermodynamicCost(config: ResolvedConfiguration): TaggedValue<Double> {
        val total = (config.spatialDimensions + config.compactDimensions).toDouble()
        val baseline = 10.0 // 3 spatial + 7 compact
        val cost = total / baseline
        return TaggedValue(cost, Fidelity.EXACT)
    }

    /**
     * Degrees of freedom per rigid particle in d spatial dimensions.
     *
     * Translational DOF = d
     * Rotational DOF = d*(d-1)/2
     * Total = d + d*(d-1)/2 = d*(d+1)/2
     */
    fun degreesOfFreedom(config: ResolvedConfiguration): TaggedValue<Double> {
        val d = config.spatialDimensions.toDouble()
        val dof = d * (d + 1.0) / 2.0
        return TaggedValue(dof, Fidelity.EXACT)
    }

    /**
     * Force law exponent from Gauss's law in d spatial dimensions.
     *
     * In d spatial dimensions, a point source produces a field
     * that falls off as r^(-(d-1)) by Gauss's law applied to
     * a (d-1)-sphere.
     */
    fun forceLawExponent(config: ResolvedConfiguration): TaggedValue<Double> {
        return TaggedValue(config.forceLawExponent, Fidelity.EXACT)
    }

    /**
     * Orders of magnitude from compact radius to Planck length.
     *
     * planck_bridge = log10(compact_radius / planck_length)
     *
     * For the standard configuration (compact_radius = planck_length),
     * this is 0. For biological scales (~10^-8 m), this is ~27.
     */
    fun planckBridgeOrders(config: ResolvedConfiguration): TaggedValue<Double> {
        val planckLength = 1.616e-35
        val orders = if (config.compactRadius > 0 && planckLength > 0) {
            log10(config.compactRadius / planckLength)
        } else {
            0.0
        }
        return TaggedValue(orders, Fidelity.EXACT)
    }
}
