package com.dupshimati.destiny

import com.dupshimati.destiny.model.CompactTopology
import com.dupshimati.destiny.model.ResolvedConfiguration
import kotlinx.serialization.json.Json
import kotlinx.serialization.json.double
import kotlinx.serialization.json.int
import kotlinx.serialization.json.jsonArray
import kotlinx.serialization.json.jsonObject
import kotlinx.serialization.json.jsonPrimitive
import org.junit.jupiter.api.Test
import java.io.File
import kotlin.test.assertEquals

// cases.json is shared with the Go tests. The two score viable universes
// differently, so this checks only whether anything can live.
class SharedCasesTest {

    @Test
    fun `agrees with the rule file on what is viable`() {
        val cases = Json.parseToJsonElement(File("../emesh/stdlib/cases.json").readText()).jsonArray
        for (case in cases.map { it.jsonObject }) {
            var config = ResolvedConfiguration.standard()
            for ((name, value) in case.getValue("set").jsonObject) {
                val v = value.jsonPrimitive
                config = when (name) {
                    "spatial_dimensions" -> config.copy(spatialDimensions = v.int)
                    "temporal_dimensions" -> config.copy(temporalDimensions = v.int)
                    "compact_dimensions" -> config.copy(compactDimensions = v.int)
                    "compact_topology" -> config.copy(
                        compactTopology = when (v.content) {
                            "calabi_yau_3" -> CompactTopology.CalabiYau()
                            "toroidal" -> CompactTopology.Toroidal
                            else -> error("unmapped topology ${v.content}")
                        }
                    )
                    else -> error("unmapped ME $name")
                }
            }
            assertEquals(
                case.getValue("viability").jsonPrimitive.double > 0,
                DestinyProcessor.compute(config).overallViability > 0,
                case.getValue("name").jsonPrimitive.content,
            )
        }
    }
}
