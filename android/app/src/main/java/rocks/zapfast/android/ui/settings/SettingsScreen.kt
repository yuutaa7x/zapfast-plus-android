package rocks.zapfast.android.ui.settings

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.OutlinedCard
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import rocks.zapfast.android.R
import rocks.zapfast.android.service.ServiceState
import rocks.zapfast.android.service.ServiceStatus

private val placeholderOptions = listOf(
    R.string.settings_gb_messages,
    R.string.settings_gb_status,
    R.string.settings_gb_view_once,
    R.string.settings_gb_hd_status,
)

@Composable
fun SettingsScreen(
    serviceStatus: ServiceStatus,
    hasAccounts: Boolean,
    notificationPermissionGranted: Boolean,
    onStartService: () -> Unit,
    onStopService: () -> Unit,
    onRequestNotificationPermission: () -> Unit,
) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(
            text = stringResource(R.string.settings_title),
            style = MaterialTheme.typography.headlineSmall,
        )
        ServiceCard(
            serviceStatus = serviceStatus,
            hasAccounts = hasAccounts,
            notificationPermissionGranted = notificationPermissionGranted,
            onStartService = onStartService,
            onStopService = onStopService,
            onRequestNotificationPermission = onRequestNotificationPermission,
        )
        Text(
            text = stringResource(R.string.settings_placeholder),
            style = MaterialTheme.typography.bodyMedium,
        )
        placeholderOptions.forEach { titleRes ->
            OutlinedCard(modifier = Modifier.fillMaxWidth()) {
                Row(
                    modifier = Modifier.fillMaxWidth().padding(16.dp),
                    horizontalArrangement = Arrangement.spacedBy(12.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Text(
                        text = stringResource(titleRes),
                        modifier = Modifier.weight(1f),
                        style = MaterialTheme.typography.bodyLarge,
                    )
                    Text(
                        text = stringResource(R.string.settings_coming_soon),
                        style = MaterialTheme.typography.labelMedium,
                        color = MaterialTheme.colorScheme.onSurfaceVariant,
                        textAlign = TextAlign.End,
                    )
                }
            }
        }
    }
}

@Composable
private fun ServiceCard(
    serviceStatus: ServiceStatus,
    hasAccounts: Boolean,
    notificationPermissionGranted: Boolean,
    onStartService: () -> Unit,
    onStopService: () -> Unit,
    onRequestNotificationPermission: () -> Unit,
) {
    OutlinedCard(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            Text(
                text = stringResource(R.string.service_title),
                style = MaterialTheme.typography.titleMedium,
            )
            Text(
                text = serviceStatusLabel(serviceStatus),
                style = MaterialTheme.typography.bodyMedium,
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                if (serviceStatus.isActive) {
                    OutlinedButton(onClick = onStopService) {
                        Text(text = stringResource(R.string.service_stop))
                    }
                } else {
                    Button(
                        onClick = onStartService,
                        enabled = hasAccounts && serviceStatus.state != ServiceState.STARTING,
                    ) {
                        Text(text = stringResource(R.string.service_start))
                    }
                }
            }
            if (notificationPermissionGranted) {
                Text(
                    text = stringResource(R.string.service_notifications_granted),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                )
            } else {
                Text(
                    text = stringResource(R.string.service_notifications_denied),
                    style = MaterialTheme.typography.bodySmall,
                    color = MaterialTheme.colorScheme.error,
                )
                TextButton(onClick = onRequestNotificationPermission) {
                    Text(text = stringResource(R.string.service_allow_notifications))
                }
            }
        }
    }
}

@Composable
private fun serviceStatusLabel(status: ServiceStatus): String = when (status.state) {
    ServiceState.STOPPED -> stringResource(R.string.service_status_stopped)
    ServiceState.STARTING -> stringResource(R.string.service_status_starting)
    ServiceState.RUNNING -> stringResource(
        R.string.service_status_running,
        status.accountCount,
        status.connectedCount,
    )
    ServiceState.ERROR -> stringResource(R.string.service_status_error)
}
