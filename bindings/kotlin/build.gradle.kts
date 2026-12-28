import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    kotlin("jvm") version "2.5.0"
    `java-library`
    `maven-publish`
    signing
}

repositories {
    mavenCentral()
}

dependencies {
    implementation("net.java.dev.jna:jna:5.19.1")
    testImplementation(kotlin("test"))
}

val generateBindings =
    tasks.register<Exec>("generateBindings") {
        description = "Rust 라이브러리를 빌드하고 Kotlin 코드를 생성한다."
        commandLine("bash", "../../scripts/generate-bindings.sh")
    }

val prebuiltNativesDir = providers.gradleProperty("prebuiltNativesDir").orNull

sourceSets.main {
    kotlin.srcDir(files("build/generated/kotlin").builtBy(generateBindings))
    if (prebuiltNativesDir != null) {
        resources.srcDir(file(prebuiltNativesDir))
    } else {
        resources.srcDir(files("build/generated/resources").builtBy(generateBindings))
    }
}

java {
    sourceCompatibility = JavaVersion.VERSION_17
    targetCompatibility = JavaVersion.VERSION_17
    withSourcesJar()
    withJavadocJar()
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

publishing {
    repositories {
        maven {
            name = "verification"
            url = layout.buildDirectory.dir("verification-repository").get().asFile.toURI()
        }
    }
    publications {
        create<MavenPublication>("maven") {
            from(components["java"])

            pom {
                name.set("polyhangul")
                description.set("한글 처리 라이브러리 (자모 분해·조합, 초성 검색, 조사, 표준 발음, 로마자, 숫자 읽기, 한영 자판 변환)")
                url.set("https://github.com/clroot/polyhangul")

                licenses {
                    license {
                        name.set("MIT License")
                        url.set("https://opensource.org/licenses/MIT")
                    }
                }

                developers {
                    developer {
                        id.set("clroot")
                        name.set("clroot")
                        email.set("geonhwan.cha@clroot.io")
                        url.set("https://github.com/clroot")
                    }
                }

                scm {
                    connection.set("scm:git:git://github.com/clroot/polyhangul.git")
                    developerConnection.set("scm:git:ssh://github.com/clroot/polyhangul.git")
                    url.set("https://github.com/clroot/polyhangul")
                }
            }
        }
    }
}

val signingKeyProvider =
    providers.gradleProperty("signingKey").orElse(providers.environmentVariable("GPG_SIGNING_KEY"))
val signingPasswordProvider =
    providers.gradleProperty("signingPassword").orElse(providers.environmentVariable("GPG_SIGNING_PASSWORD"))

signing {
    val signingKey = signingKeyProvider.orNull
    val signingPassword = signingPasswordProvider.orNull

    if (signingKey != null && signingPassword != null) {
        useInMemoryPgpKeys(signingKey, signingPassword)
    }

    sign(publishing.publications["maven"])
}

tasks.withType<Sign>().configureEach {
    val hasSigningKey = signingKeyProvider.isPresent
    onlyIf { hasSigningKey }
}
