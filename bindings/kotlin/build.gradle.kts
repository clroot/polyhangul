import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    kotlin("jvm") version "2.5.0"
    `java-library`
}

repositories {
    mavenCentral()
}

dependencies {
    implementation("net.java.dev.jna:jna:5.19.1")
    testImplementation(kotlin("test"))
}

val generateBindings by tasks.registering(Exec::class) {
    description = "Rust 라이브러리를 빌드하고 Kotlin 코드를 생성한다."
    commandLine("bash", "../../scripts/generate-bindings.sh")
}

sourceSets.main {
    kotlin.srcDir(files("build/generated/kotlin").builtBy(generateBindings))
    resources.srcDir(files("build/generated/resources").builtBy(generateBindings))
}

java {
    sourceCompatibility = JavaVersion.VERSION_17
    targetCompatibility = JavaVersion.VERSION_17
}

kotlin {
    compilerOptions {
        jvmTarget = JvmTarget.JVM_17
    }
}

tasks.test {
    useJUnitPlatform()
    jvmArgs("--enable-native-access=ALL-UNNAMED")
}
