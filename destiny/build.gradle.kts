plugins {
    kotlin("jvm") version "2.3.20"
    application
}

group = "com.dupshimati"
version = "0.1.0"

repositories {
    mavenCentral()
}

dependencies {
    // Coroutines for concurrent destiny computation.
    implementation("org.jetbrains.kotlinx:kotlinx-coroutines-core:1.10.2")

    // Serialization.
    implementation("org.jetbrains.kotlinx:kotlinx-serialization-json:1.10.0")

    // Testing.
    testImplementation(kotlin("test"))
    testImplementation("org.jetbrains.kotlinx:kotlinx-coroutines-test:1.10.2")
}

java {
    toolchain {
        languageVersion.set(JavaLanguageVersion.of(21))
    }
}

tasks.test {
    useJUnitPlatform()
}

application {
    mainClass.set("com.dupshimati.destiny.DestinyProcessorKt")
}
