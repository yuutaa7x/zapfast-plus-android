package rocks.zapfast.android.ui.accounts

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedCard
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import rocks.zapfast.android.R
import rocks.zapfast.android.rust.AccountSessionState
import rocks.zapfast.android.rust.AccountSummary
import rocks.zapfast.android.rust.PairingView

@Composable
fun AccountsScreen(
    state: AccountsUiState,
    onAdd: (String) -> Unit,
    onSelect: (String) -> Unit,
    onRemove: (String) -> Unit,
    onRefresh: () -> Unit,
    onConnect: (String) -> Unit,
    onDisconnect: (String) -> Unit,
) {
    var showAddDialog by rememberSaveable { mutableStateOf(false) }
    var pendingDeleteId by rememberSaveable { mutableStateOf<String?>(null) }
    val pendingDelete = state.accounts.firstOrNull { it.id == pendingDeleteId }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Text(
                text = stringResource(R.string.accounts_title),
                style = MaterialTheme.typography.headlineSmall,
            )
            TextButton(
                onClick = onRefresh,
                enabled = !state.loading && !state.busy,
            ) {
                Text(text = stringResource(R.string.accounts_refresh))
            }
        }

        state.error?.let { message ->
            Text(
                text = message,
                color = MaterialTheme.colorScheme.error,
                style = MaterialTheme.typography.bodyMedium,
            )
        }

        if (state.loading && state.accounts.isEmpty()) {
            Row(
                horizontalArrangement = Arrangement.spacedBy(12.dp),
                verticalAlignment = Alignment.CenterVertically,
            ) {
                CircularProgressIndicator()
                Text(text = stringResource(R.string.accounts_loading))
            }
        } else if (state.accounts.isEmpty()) {
            Text(
                text = stringResource(R.string.accounts_empty),
                style = MaterialTheme.typography.bodyMedium,
            )
        } else {
            state.accounts.forEach { account ->
                AccountCard(
                    account = account,
                    enabled = !state.busy,
                    pairing = state.pairing[account.id],
                    onSelect = { onSelect(account.id) },
                    onDelete = { pendingDeleteId = account.id },
                    onConnect = { onConnect(account.id) },
                    onDisconnect = { onDisconnect(account.id) },
                )
            }
        }

        Button(
            onClick = { showAddDialog = true },
            enabled = !state.busy,
        ) {
            Text(text = stringResource(R.string.accounts_add))
        }
    }

    if (showAddDialog) {
        var name by rememberSaveable { mutableStateOf("") }
        AlertDialog(
            onDismissRequest = { showAddDialog = false },
            title = { Text(text = stringResource(R.string.accounts_add_title)) },
            text = {
                OutlinedTextField(
                    value = name,
                    onValueChange = { name = it },
                    label = { Text(text = stringResource(R.string.accounts_name_label)) },
                    placeholder = { Text(text = stringResource(R.string.accounts_name_hint)) },
                    singleLine = true,
                )
            },
            confirmButton = {
                TextButton(
                    onClick = {
                        onAdd(name)
                        showAddDialog = false
                    },
                    enabled = name.isNotBlank() && !state.busy,
                ) {
                    Text(text = stringResource(R.string.accounts_save))
                }
            },
            dismissButton = {
                TextButton(onClick = { showAddDialog = false }) {
                    Text(text = stringResource(R.string.accounts_cancel))
                }
            },
        )
    }

    if (pendingDelete != null) {
        AlertDialog(
            onDismissRequest = { pendingDeleteId = null },
            title = { Text(text = stringResource(R.string.accounts_delete_title)) },
            text = {
                Text(
                    text = stringResource(
                        R.string.accounts_delete_message,
                        pendingDelete.displayName,
                    ),
                )
            },
            confirmButton = {
                TextButton(
                    onClick = {
                        onRemove(pendingDelete.id)
                        pendingDeleteId = null
                    },
                    enabled = !state.busy,
                ) {
                    Text(
                        text = stringResource(R.string.accounts_delete_confirm),
                        color = MaterialTheme.colorScheme.error,
                    )
                }
            },
            dismissButton = {
                TextButton(onClick = { pendingDeleteId = null }) {
                    Text(text = stringResource(R.string.accounts_cancel))
                }
            },
        )
    }
}

@Composable
private fun AccountCard(
    account: AccountSummary,
    enabled: Boolean,
    pairing: PairingView?,
    onSelect: () -> Unit,
    onDelete: () -> Unit,
    onConnect: () -> Unit,
    onDisconnect: () -> Unit,
) {
    OutlinedCard(modifier = Modifier.fillMaxWidth()) {
        Column(
            modifier = Modifier.padding(16.dp),
            verticalArrangement = Arrangement.spacedBy(4.dp),
        ) {
            Row(
                modifier = Modifier.fillMaxWidth(),
                horizontalArrangement = Arrangement.SpaceBetween,
                verticalAlignment = Alignment.CenterVertically,
            ) {
                Text(
                    text = account.displayName,
                    style = MaterialTheme.typography.titleMedium,
                )
                if (account.active) {
                    Text(
                        text = stringResource(R.string.accounts_active),
                        color = MaterialTheme.colorScheme.primary,
                        style = MaterialTheme.typography.labelMedium,
                    )
                }
            }
            Text(
                text = stringResource(R.string.accounts_id, account.id),
                style = MaterialTheme.typography.bodySmall,
            )
            Text(
                text = stringResource(sessionStateLabel(account.sessionState)),
                style = MaterialTheme.typography.bodyMedium,
            )
            Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                if (!account.active) {
                    TextButton(onClick = onSelect, enabled = enabled) {
                        Text(text = stringResource(R.string.accounts_select))
                    }
                }
                when (account.sessionState) {
                    AccountSessionState.UNPAIRED,
                    AccountSessionState.PAIRING,
                    AccountSessionState.FAILED,
                    AccountSessionState.DISCONNECTED,
                    AccountSessionState.LOGGED_OUT,
                    -> TextButton(onClick = onConnect, enabled = enabled) {
                        Text(text = stringResource(R.string.accounts_connect))
                    }
                    else -> TextButton(onClick = onDisconnect, enabled = enabled) {
                        Text(text = stringResource(R.string.accounts_disconnect))
                    }
                }
                TextButton(onClick = onDelete, enabled = enabled) {
                    Text(text = stringResource(R.string.accounts_delete))
                }
            }
            pairing?.qr?.modules?.let { modules ->
                val moduleCount = modules.size.coerceAtLeast(1)
                val qrSize = (6.dp * moduleCount).coerceAtMost(192.dp)
                Canvas(modifier = Modifier.size(qrSize)) {
                    val cell = size.width / moduleCount
                    modules.forEachIndexed { rowIndex, row ->
                        row.forEachIndexed { columnIndex, dark ->
                            if (dark) {
                                drawRect(
                                    color = Color.Black,
                                    topLeft = Offset(columnIndex * cell, rowIndex * cell),
                                    size = Size(cell, cell),
                                )
                            } else {
                                drawRect(
                                    color = Color.White,
                                    topLeft = Offset(columnIndex * cell, rowIndex * cell),
                                    size = Size(cell, cell),
                                )
                            }
                        }
                    }
                }
                pairing.pairCode?.let { code ->
                    Text(text = code, style = MaterialTheme.typography.bodySmall)
                }
            }
        }
    }
}

private fun sessionStateLabel(state: AccountSessionState): Int = when (state) {
    AccountSessionState.UNPAIRED -> R.string.accounts_state_unpaired
    AccountSessionState.PAIRING -> R.string.accounts_state_pairing
    AccountSessionState.LINKED -> R.string.accounts_state_linked
    AccountSessionState.CONNECTING -> R.string.accounts_state_connecting
    AccountSessionState.CONNECTED -> R.string.accounts_state_connected
    AccountSessionState.DISCONNECTED -> R.string.accounts_state_disconnected
    AccountSessionState.LOGGED_OUT -> R.string.accounts_state_logged_out
    AccountSessionState.FAILED -> R.string.accounts_state_failed
}
