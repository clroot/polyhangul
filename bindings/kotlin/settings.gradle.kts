pluginManagement {
    repositories {
        mavenCentral()
        gradlePluginPortal()
    }
}

plugins {
    id("com.gradleup.nmcp.settings") version "1.6.2"
}

rootProject.name = "polyhangul"

nmcpSettings {
    centralPortal {
        username =
            providers.environmentVariable("SONATYPE_USERNAME").orNull
                ?: providers.gradleProperty("sonatypeUsername").orNull
        password =
            providers.environmentVariable("SONATYPE_PASSWORD").orNull
                ?: providers.gradleProperty("sonatypePassword").orNull
        publishingType = "AUTOMATIC"
    }
}
