plugins {
    kotlin("jvm") version "2.4.21"
    application
}

group = "com.dupshimati"
version = "0.2.0"

repositories {
    mavenCentral()
}

dependencies {
    // Serialization.
    implementation("org.jetbrains.kotlinx:kotlinx-serialization-json:1.13.0")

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
