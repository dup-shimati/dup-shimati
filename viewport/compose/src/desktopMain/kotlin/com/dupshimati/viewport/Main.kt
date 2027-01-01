package com.dupshimati.viewport

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.window.Window
import androidx.compose.ui.window.application
import androidx.compose.ui.window.rememberWindowState
import java.util.Locale

fun main() = application {
    Window(
        onCloseRequest = ::exitApplication,
        title = "Dup Shimati - Tablet of Destinies",
        state = rememberWindowState(width = 1200.dp, height = 800.dp),
    ) {
        TabletApp()
    }
}

@Composable
fun TabletApp() {
    var state by remember { mutableStateOf(TabletState()) }
    var currentScreen by remember { mutableStateOf(Screen.GATE_NAVIGATOR) }

    MaterialTheme(
        colorScheme = darkColorScheme(
            primary = Color(0xFF7C4DFF),
            secondary = Color(0xFF00BCD4),
            surface = Color(0xFF1A1A2E),
            background = Color(0xFF0F0F23),
            onBackground = Color(0xFFE0E0E0),
            onSurface = Color(0xFFE0E0E0),
        )
    ) {
        Row(modifier = Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background)) {
            // Sidebar navigation.
            NavigationRail(
                containerColor = MaterialTheme.colorScheme.surface,
            ) {
                Screen.entries.forEach { screen ->
                    NavigationRailItem(
                        selected = currentScreen == screen,
                        onClick = { currentScreen = screen },
                        icon = {},
                        label = { Text(screen.name.replace("_", " "), fontSize = 10.sp) },
                    )
                }
            }

            // Main content.
            Column(modifier = Modifier.fillMaxSize().padding(16.dp)) {
                // Title bar.
                TitleBar(state)
                Spacer(modifier = Modifier.height(16.dp))

                // Gate navigator (always visible).
                GateNavigator(state.currentGate) { gate ->
                    state = state.copy(currentGate = gate)
                }
                Spacer(modifier = Modifier.height(16.dp))

                // Screen content.
                when (currentScreen) {
                    Screen.GATE_NAVIGATOR -> GateDetailView(state)
                    Screen.ME_EDITOR -> MEEditorView(state)
                    Screen.DESTINY_VIEW -> DestinyView(state)
                    Screen.HEALTH_DASHBOARD -> HealthDashboardView(state)
                    Screen.DECREE_LOG -> DecreeLogView(state)
                    Screen.HOLDER_PROFILE -> HolderView(state)
                }
            }
        }
    }
}

@Composable
fun TitleBar(state: TabletState) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.SpaceBetween,
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Text(
            "DUP SHIMATI",
            fontSize = 24.sp,
            fontWeight = FontWeight.Bold,
            fontFamily = FontFamily.Monospace,
            color = MaterialTheme.colorScheme.primary,
        )
        MeLamIndicator(state.healthStatus.meLam, state.healthStatus.status)
    }
}

@Composable
fun MeLamIndicator(value: Double, status: String) {
    val color = when {
        value >= 0.4 && value <= 0.7 -> Color(0xFF00E676)
        value < 0.2 || value > 0.9 -> Color(0xFFFF1744)
        else -> Color(0xFFFFAB00)
    }
    Row(verticalAlignment = Alignment.CenterVertically) {
        Text("Me-lam: ", color = Color.Gray, fontFamily = FontFamily.Monospace)
        Text("%.3f".format(Locale.ROOT, value), color = color, fontWeight = FontWeight.Bold, fontFamily = FontFamily.Monospace)
        Text(" ($status)", color = Color.Gray, fontSize = 12.sp, fontFamily = FontFamily.Monospace)
    }
}

@Composable
fun GateNavigator(currentGate: Int, onGateSelected: (Int) -> Unit) {
    Row(
        modifier = Modifier.fillMaxWidth(),
        horizontalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        Text("Gates: ", color = Color.Gray, fontFamily = FontFamily.Monospace, modifier = Modifier.align(Alignment.CenterVertically))
        for (g in 1..7) {
            val info = gateItems[g]
            val isActive = g == currentGate
            Button(
                onClick = { onGateSelected(g) },
                colors = ButtonDefaults.buttonColors(
                    containerColor = if (isActive) MaterialTheme.colorScheme.primary else Color(0xFF2A2A3E),
                ),
                contentPadding = PaddingValues(horizontal = 12.dp, vertical = 4.dp),
            ) {
                Text(
                    "$g",
                    fontFamily = FontFamily.Monospace,
                    fontWeight = if (isActive) FontWeight.Bold else FontWeight.Normal,
                )
            }
        }
        Spacer(modifier = Modifier.width(8.dp))
        val info = gateItems[currentGate]
        if (info != null) {
            Text(
                "${info.item} - ${info.strippedLayer}",
                color = Color.Gray,
                fontSize = 12.sp,
                fontFamily = FontFamily.Monospace,
                modifier = Modifier.align(Alignment.CenterVertically),
            )
        }
    }
}

@Composable
fun GateDetailView(state: TabletState) {
    Text("Gate Navigator", fontSize = 18.sp, fontWeight = FontWeight.Bold, color = Color.White)
    Spacer(modifier = Modifier.height(8.dp))
    Text(
        if (state.narrative.isNotEmpty()) state.narrative else "Select a gate level to view ME at that abstraction.",
        color = Color.Gray,
        fontFamily = FontFamily.Monospace,
    )
}

@Composable
fun MEEditorView(state: TabletState) {
    Text("ME Parameters", fontSize = 18.sp, fontWeight = FontWeight.Bold, color = Color.White)
    Spacer(modifier = Modifier.height(8.dp))
    LazyColumn {
        items(state.meValues.entries.toList()) { (id, value) ->
            Row(
                modifier = Modifier.fillMaxWidth().padding(vertical = 2.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text(id, color = Color(0xFF64B5F6), fontFamily = FontFamily.Monospace)
                Text(value.display(), color = Color(0xFFA5D6A7), fontFamily = FontFamily.Monospace)
            }
        }
        items(state.computedValues.entries.toList()) { (id, value) ->
            Row(
                modifier = Modifier.fillMaxWidth().padding(vertical = 2.dp),
                horizontalArrangement = Arrangement.SpaceBetween,
            ) {
                Text(id, color = Color(0xFFFFB74D), fontFamily = FontFamily.Monospace)
                Text(value.display(), color = Color(0xFFFFB74D), fontFamily = FontFamily.Monospace)
            }
        }
    }
}

@Composable
fun DestinyView(state: TabletState) {
    val d = state.destinyResult
    Text("Destiny", fontSize = 18.sp, fontWeight = FontWeight.Bold, color = Color.White)
    Spacer(modifier = Modifier.height(8.dp))
    if (d == null) {
        Text("No destiny computed yet. Press Compute.", color = Color.Gray, fontFamily = FontFamily.Monospace)
    } else {
        Column {
            DestinyRow("Orbital Stability", d.orbitalStability)
            DestinyRow("Atomic Binding", d.atomicBinding)
            DestinyRow("Stellar Formation", d.stellarFormation)
            DestinyRow("Molecular Chemistry", d.molecularChemistry)
            Spacer(modifier = Modifier.height(8.dp))
            Text("Viability: %.1f%%".format(Locale.ROOT, d.overallViability * 100), color = Color.White, fontFamily = FontFamily.Monospace)
            Spacer(modifier = Modifier.height(8.dp))
            Text("Annuna Judgment", fontWeight = FontWeight.Bold, color = Color.White)
            d.annunaVerdicts.forEach { v ->
                val mark = if (v.passed) "PASS" else "FAIL"
                val color = if (v.passed) Color(0xFF00E676) else Color(0xFFFF1744)
                Text("  ${v.name}: $mark - ${v.reason}", color = color, fontSize = 12.sp, fontFamily = FontFamily.Monospace)
            }
        }
    }
}

@Composable
fun DestinyRow(label: String, value: Boolean) {
    Row(modifier = Modifier.fillMaxWidth().padding(vertical = 1.dp)) {
        Text("$label: ", color = Color.Gray, fontFamily = FontFamily.Monospace)
        Text(
            if (value) "YES" else "NO",
            color = if (value) Color(0xFF00E676) else Color(0xFFFF1744),
            fontWeight = FontWeight.Bold,
            fontFamily = FontFamily.Monospace,
        )
    }
}

@Composable
fun HealthDashboardView(state: TabletState) {
    val h = state.healthStatus
    Text("Health Dashboard", fontSize = 18.sp, fontWeight = FontWeight.Bold, color = Color.White)
    Spacer(modifier = Modifier.height(8.dp))
    Column(modifier = Modifier.fillMaxWidth()) {
        Text("Me-lam Components:", fontWeight = FontWeight.Bold, color = Color.White, fontFamily = FontFamily.Monospace)
        ComponentBar("E (Exploration)", h.e)
        ComponentBar("D (Discovery)", h.d)
        ComponentBar("N (Novelty)", h.n)
        ComponentBar("C (Convergence)", h.c)
        ComponentBar("I (Integrity)", h.i)
        Spacer(modifier = Modifier.height(8.dp))
        Text("Action: ${h.action}", color = Color(0xFFFFAB00), fontFamily = FontFamily.Monospace)
        Text("Crypto: ${h.cryptoHealth}", color = Color.Gray, fontFamily = FontFamily.Monospace)
        Text("Maturity: ${h.maturity}", color = Color.Gray, fontFamily = FontFamily.Monospace)
    }
}

@Composable
fun ComponentBar(label: String, value: Double) {
    Row(modifier = Modifier.fillMaxWidth().padding(vertical = 2.dp), verticalAlignment = Alignment.CenterVertically) {
        Text("%-20s".format(label), color = Color.Gray, fontFamily = FontFamily.Monospace, fontSize = 12.sp)
        LinearProgressIndicator(
            progress = { value.toFloat().coerceIn(0f, 1f) },
            modifier = Modifier.weight(1f).height(8.dp),
            color = when {
                value < 0.2 -> Color(0xFFFF1744)
                value > 0.8 -> Color(0xFFFFAB00)
                else -> Color(0xFF00E676)
            },
        )
        Text(" %.2f".format(Locale.ROOT, value), color = Color.Gray, fontFamily = FontFamily.Monospace, fontSize = 12.sp)
    }
}

@Composable
fun DecreeLogView(state: TabletState) {
    Text("Decree Log", fontSize = 18.sp, fontWeight = FontWeight.Bold, color = Color.White)
    Spacer(modifier = Modifier.height(8.dp))
    Text("Total decrees: ${state.decreeCount}", color = Color.Gray, fontFamily = FontFamily.Monospace)
    Text("(Connect to a running Tablet to stream decrees)", color = Color.Gray, fontSize = 12.sp, fontFamily = FontFamily.Monospace)
}

@Composable
fun HolderView(state: TabletState) {
    Text("Holder Profile", fontSize = 18.sp, fontWeight = FontWeight.Bold, color = Color.White)
    Spacer(modifier = Modifier.height(8.dp))
    Text(
        if (state.holderActive) "Holder: ACTIVE" else "Holder: INACTIVE",
        color = if (state.holderActive) Color(0xFF00E676) else Color(0xFFFF1744),
        fontFamily = FontFamily.Monospace,
    )
}
