package com.dupshimati.viewport

import java.util.Locale

/**
 * Dup Shimati - Kotlin Multiplatform Compose Viewport
 *
 * This is the cross-platform GUI for interacting with the Tablet.
 * Target platforms: Desktop (JVM), Android, iOS (via Kotlin/Native).
 *
 * Communicates with the ME Engine via gRPC (M5.1).
 *
 * ## Architecture
 *
 * ```
 * [Compose UI] -> [ViewModel] -> [gRPC Client] -> [ME Engine]
 *                      |
 *                      v
 *               [State Model]
 * ```
 *
 * ## Screens
 *
 * 1. GateNavigator: Descend/ascend through the Seven Gates
 * 2. MEEditor: Edit ME parameter values
 * 3. DestinyView: Display computed destiny with GALA interpretation
 * 4. HealthDashboard: Me-lam gauge, component signals, crypto health
 * 5. DecreeLog: Tail the WAL decree stream
 * 6. HolderProfile: Authority state, session info
 */

// --- State Model ---

/** Represents the full UI state at any point in time. */
data class TabletState(
    val connected: Boolean = false,
    val currentGate: Int = 0,
    val meValues: Map<String, MEValue> = emptyMap(),
    val computedValues: Map<String, MEValue> = emptyMap(),
    val narrative: String = "",
    val destinyResult: DestinyResult? = null,
    val galaInterpretation: String = "",
    val healthStatus: HealthStatus = HealthStatus(),
    val holderActive: Boolean = false,
    val decreeCount: Long = 0,
    val errorMessage: String? = null,
)

/** A typed ME value for display. */
sealed class MEValue {
    data class IntValue(val value: Long) : MEValue()
    data class FloatValue(val value: Double) : MEValue()
    data class BoolValue(val value: Boolean) : MEValue()
    data class EnumValue(val value: String) : MEValue()

    fun display(): String = when (this) {
        is IntValue -> value.toString()
        is FloatValue -> "%.6g".format(Locale.ROOT, value)
        is BoolValue -> if (value) "true" else "false"
        is EnumValue -> value
    }
}

/** Destiny computation result for UI display. */
data class DestinyResult(
    val orbitalStability: Boolean = false,
    val atomicBinding: Boolean = false,
    val stellarFormation: Boolean = false,
    val molecularChemistry: Boolean = false,
    val thermodynamicCost: Double = 0.0,
    val biologicalViability: Double = 0.0,
    val overallViability: Double = 0.0,
    val annunaVerdicts: List<AnnunaVerdict> = emptyList(),
    val allPassed: Boolean = false,
)

/** Single Annuna judge verdict. */
data class AnnunaVerdict(
    val judgeId: Int,
    val name: String,
    val passed: Boolean,
    val reason: String,
)

/** System health for the me-lam dashboard. */
data class HealthStatus(
    val meLam: Double = 0.0,
    val status: String = "UNKNOWN",
    val action: String = "none",
    val e: Double = 0.0,
    val d: Double = 0.0,
    val n: Double = 0.0,
    val c: Double = 0.0,
    val i: Double = 0.0,
    val cryptoHealth: String = "FRESH",
    val maturity: String = "NASCENT",
)

// --- Gate Display Data ---

/** The seven items stripped at each gate. */
val gateItems = mapOf(
    1 to GateInfo("Shugurra", "Crown of the Steppe", "Sovereignty/narrative"),
    2 to GateInfo("Lapis Beads", "Small Lapis Stones", "Communication/labels"),
    3 to GateInfo("Double Strand", "Twin Beads", "Dependencies/relationships"),
    4 to GateInfo("Breastplate", "Come, Man, Come!", "Validation/constraints"),
    5 to GateInfo("Gold Ring", "Ring of Authority", "Commitment/signatures"),
    6 to GateInfo("Measuring Rod", "Lapis Rod and Line", "Computation/fidelity"),
    7 to GateInfo("Royal Robe", "Pala Garment", "Identity/existence"),
)

data class GateInfo(
    val item: String,
    val sumerianName: String,
    val strippedLayer: String,
)

// --- Compose UI Skeleton ---
// NOTE: Actual @Composable functions require the Compose compiler plugin.
// This file defines the data model and screen structure.
// Implementation requires: build.gradle.kts with compose-multiplatform plugin.

/**
 * Screen definitions for the Compose navigation graph.
 */
enum class Screen {
    GATE_NAVIGATOR,
    ME_EDITOR,
    DESTINY_VIEW,
    HEALTH_DASHBOARD,
    DECREE_LOG,
    HOLDER_PROFILE,
}

/**
 * Actions the UI can dispatch to the ViewModel.
 */
sealed class TabletAction {
    data class SetME(val meId: String, val value: MEValue) : TabletAction()
    data class TraverseGate(val direction: String, val target: Int = 0) : TabletAction()
    data object ComputeDestiny : TabletAction()
    data object RefreshHealth : TabletAction()
    data object ClaimTablet : TabletAction()
    data object CreateSnapshot : TabletAction()
    data class NavigateTo(val screen: Screen) : TabletAction()
}
