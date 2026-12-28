import java.util.Properties
import javax.inject.Inject
import org.jetbrains.kotlin.gradle.dsl.JvmTarget

plugins {
    id("com.android.application")
    id("org.jetbrains.kotlin.android")
    id("rust")
}

val tauriProperties = Properties().apply {
    val propFile = file("tauri.properties")
    if (propFile.exists()) {
        propFile.inputStream().use { load(it) }
    }
}

/** Created on each computer that builds releases. It is never committed. */
val signing = Properties().apply {
    val propFile = rootProject.file("keystore.properties")
    if (propFile.exists()) {
        propFile.inputStream().use { load(it) }
    }
}

/** The Kotlin part must have the same version as the Rust part. */
val certificateCheckVersion = file("../../../../Cargo.lock").readText()
    .substringAfter("name = \"rustls-platform-verifier-android\"")
    .substringAfter("version = \"")
    .substringBefore("\"")

/** The certificate check's own package, which holds its network security config. */
val certificateCheckPackage: Configuration by configurations.creating {
    isCanBeConsumed = false
    isTransitive = false
}

/**
 * An app has a single network security config, and ours would replace the one of the certificate
 * check. That one lets Android download revocation lists over http from the hosts of known
 * certificate authorities. Without them, Android reports valid certificates as revoked.
 * So the build joins both, and new hosts arrive with each update of the certificate check.
 */
abstract class JoinNetworkSecurityConfigs : DefaultTask() {
    @get:InputFiles
    abstract val certificateCheck: ConfigurableFileCollection

    @get:InputFile
    abstract val ownConfig: RegularFileProperty

    @get:OutputDirectory
    abstract val resources: DirectoryProperty

    @get:Inject
    abstract val archives: ArchiveOperations

    @TaskAction
    fun join() {
        val end = "</network-security-config>"
        val theirs = archives.zipTree(certificateCheck.singleFile)
            .matching { include("res/xml/network_security_config.xml") }
            .singleFile.readText()
        val ours = ownConfig.get().asFile.readText()
        check(theirs.contains(end) && ours.contains(end)) { "A network security config has no end" }
        val ownRules = ours.substringAfter("<network-security-config>").substringBefore(end)
        val joined = resources.file("xml/network_security_config.xml").get().asFile
        joined.parentFile.mkdirs()
        joined.writeText(theirs.replace(end, "$ownRules$end"))
    }
}

val joinNetworkSecurityConfigs = tasks.register<JoinNetworkSecurityConfigs>("joinNetworkSecurityConfigs") {
    certificateCheck.from(certificateCheckPackage)
    ownConfig.set(file("src/main/network_security_config.xml"))
}

androidComponents {
    onVariants { variant ->
        variant.sources.res?.addGeneratedSourceDirectory(
            joinNetworkSecurityConfigs,
            JoinNetworkSecurityConfigs::resources,
        )
    }
}

android {
    compileSdk = 37
    namespace = "app.plectra"
    defaultConfig {
        manifestPlaceholders["usesCleartextTraffic"] = "false"
        applicationId = "app.plectra"
        minSdk = 24
        // From 37 on, reaching a Nextcloud on the home network needs another permission.
        targetSdk = 36
        versionCode = tauriProperties.getProperty("tauri.android.versionCode", "1").toInt()
        versionName = tauriProperties.getProperty("tauri.android.versionName", "1.0")
    }
    signingConfigs {
        if (!signing.isEmpty) {
            create("release") {
                storeFile = file(signing.getProperty("storeFile"))
                storePassword = signing.getProperty("password")
                keyAlias = signing.getProperty("keyAlias")
                keyPassword = signing.getProperty("password")
            }
        }
    }
    buildTypes {
        getByName("debug") {
            manifestPlaceholders["usesCleartextTraffic"] = "true"
            isDebuggable = true
            isJniDebuggable = true
            isMinifyEnabled = false
            packaging {
                jniLibs.keepDebugSymbols.add("*/arm64-v8a/*.so")
                jniLibs.keepDebugSymbols.add("*/armeabi-v7a/*.so")
                jniLibs.keepDebugSymbols.add("*/x86/*.so")
                jniLibs.keepDebugSymbols.add("*/x86_64/*.so")
            }
        }
        getByName("release") {
            signingConfig = signingConfigs.findByName("release")
            optimization {
               enable = true
            }
            proguardFiles(
                *fileTree(".") {
                  include("**/*.pro")
                  exclude("build/**")
                }.files.toTypedArray()
            )
        }
    }
    compileOptions {
        sourceCompatibility = JavaVersion.VERSION_1_8
        targetCompatibility = JavaVersion.VERSION_1_8
    }
    buildFeatures {
        buildConfig = true
    }
}

kotlin {
    compilerOptions {
        jvmTarget = JvmTarget.JVM_1_8
    }
}

rust {
    rootDirRel = "../../../"
}

dependencies {
    implementation("org.rustls:rustls-platform-verifier:$certificateCheckVersion")
    certificateCheckPackage("org.rustls:rustls-platform-verifier:$certificateCheckVersion@aar")
    implementation("androidx.webkit:webkit:1.14.0")
    implementation("androidx.appcompat:appcompat:1.7.1")
    implementation("androidx.activity:activity-ktx:1.10.1")
    implementation("com.google.android.material:material:1.12.0")
    implementation("androidx.lifecycle:lifecycle-process:2.10.0")
    testImplementation("junit:junit:4.13.2")
    androidTestImplementation("androidx.test.ext:junit:1.1.4")
    androidTestImplementation("androidx.test.espresso:espresso-core:3.5.0")
}

apply(from = file("tauri.build.gradle.kts"))
