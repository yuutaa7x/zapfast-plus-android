package rocks.zapfast.android

import android.content.Context
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import java.io.File
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.withContext
import rocks.zapfast.android.rust.archiveSmokeRead
import rocks.zapfast.android.rust.archiveSmokeWrite
import rocks.zapfast.android.rust.healthCheck
import rocks.zapfast.android.security.KeystoreArchiveKeyStore

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            MaterialTheme {
                SmokeScreen(applicationContext)
            }
        }
    }
}

private data class CheckResult(val passed: Boolean, val detail: String)

private data class SmokeReport(
    val health: CheckResult,
    val keystoreArchive: CheckResult,
    val wrongKey: CheckResult,
)

@Composable
private fun SmokeScreen(context: Context) {
    var report by remember { mutableStateOf<SmokeReport?>(null) }
    LaunchedEffect(Unit) {
        report = withContext(Dispatchers.IO) { runSmokeTest(context) }
    }

    Surface(modifier = Modifier.fillMaxSize()) {
        Column(
            modifier = Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(24.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            Text(
                text = stringResource(R.string.smoke_title),
                style = MaterialTheme.typography.headlineSmall,
            )
            val current = report
            if (current == null) {
                Row(horizontalArrangement = Arrangement.spacedBy(12.dp)) {
                    CircularProgressIndicator()
                    Text(text = stringResource(R.string.smoke_loading))
                }
            } else {
                ResultRow(
                    label = stringResource(R.string.smoke_health_label),
                    result = current.health,
                )
                ResultRow(
                    label = stringResource(R.string.smoke_keystore_archive_label),
                    result = current.keystoreArchive,
                )
                ResultRow(
                    label = stringResource(R.string.smoke_wrong_key_label),
                    result = current.wrongKey,
                )
            }
        }
    }
}

@Composable
private fun ResultRow(label: String, result: CheckResult) {
    Column(verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Text(text = label, style = MaterialTheme.typography.titleMedium)
        Text(
            text = stringResource(if (result.passed) R.string.smoke_pass else R.string.smoke_fail),
            color = if (result.passed) {
                MaterialTheme.colorScheme.primary
            } else {
                MaterialTheme.colorScheme.error
            },
            style = MaterialTheme.typography.titleSmall,
        )
        Text(text = result.detail, style = MaterialTheme.typography.bodySmall)
    }
}

private const val SMOKE_ACCOUNT_ID = "phase-1-smoke-account"

private fun runSmokeTest(context: Context): SmokeReport {
    val health = runCatching {
        System.loadLibrary("zapfast_android")
        healthCheck()
    }.fold(
        onSuccess = { CheckResult(true, it) },
        onFailure = { CheckResult(false, it.safeMessage()) },
    )
    if (!health.passed) {
        val blocked = CheckResult(false, "Native library is not loaded")
        return SmokeReport(health, blocked, blocked)
    }

    val archive = File(context.filesDir, "smoke/archive.db")
    val keyStore = KeystoreArchiveKeyStore(context)
    var archiveKey: ByteArray? = null

    val keystoreArchive = try {
        val parent = archive.parentFile
            ?: throw IllegalStateException("Smoke archive has no parent directory")
        if (!parent.exists() && !parent.mkdirs()) {
            throw IllegalStateException("Could not create the smoke archive directory")
        }
        for (suffix in listOf("", "-wal", "-shm", "-journal")) {
            val file = File(parent, archive.name + suffix)
            if (file.exists() && !file.delete()) {
                throw IllegalStateException("Could not reset the smoke archive")
            }
        }
        val key = keyStore.keyForAccount(SMOKE_ACCOUNT_ID)
        archiveKey = key
        val wrote = archiveSmokeWrite(archive.absolutePath, key)
        val opened = archiveSmokeRead(archive.absolutePath, key)
        CheckResult(true, "$wrote; $opened")
    } catch (error: Exception) {
        CheckResult(false, error.safeMessage())
    }

    val wrongKey = if (!keystoreArchive.passed || archiveKey == null) {
        archiveKey?.fill(0)
        CheckResult(false, "Skipped because the archive test failed")
    } else {
        val key = archiveKey
        val wrong = key.copyOf()
        wrong[0] = (wrong[0].toInt() xor 0xFF).toByte()
        try {
            val value = archiveSmokeRead(archive.absolutePath, wrong)
            CheckResult(false, "The wrong key was accepted: $value")
        } catch (error: Exception) {
            CheckResult(true, error.safeMessage())
        } finally {
            wrong.fill(0)
            key.fill(0)
        }
    }

    return SmokeReport(health, keystoreArchive, wrongKey)
}

private fun Throwable.safeMessage(): String = message?.takeIf { it.isNotBlank() } ?: javaClass.simpleName
