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
    // Serialization.
    implementation("org.jetbrains.kotlinx:kotlinx-serialization-json:1.10.0")

    // Testing.
    testImplementation(kotlin("test"))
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
