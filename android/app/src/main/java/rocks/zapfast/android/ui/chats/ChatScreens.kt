package rocks.zapfast.android.ui.chats

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import rocks.zapfast.android.R
import rocks.zapfast.android.rust.AccountSummary

@Composable
fun ChatListScreen(
    activeAccount: AccountSummary?,
    onOpenDetail: () -> Unit,
) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(
            text = stringResource(R.string.chats_title),
            style = MaterialTheme.typography.headlineSmall,
        )
        Text(
            text = if (activeAccount == null) {
                stringResource(R.string.chats_no_active)
            } else {
                stringResource(R.string.chats_active_account, activeAccount.displayName)
            },
            style = MaterialTheme.typography.titleSmall,
        )
        Text(
            text = stringResource(R.string.chats_placeholder),
            style = MaterialTheme.typography.bodyMedium,
        )
        OutlinedButton(onClick = onOpenDetail) {
            Text(text = stringResource(R.string.chats_open_detail))
        }
    }
}

@Composable
fun ChatDetailPlaceholderScreen(onBack: () -> Unit) {
    Column(
        modifier = Modifier
            .fillMaxSize()
            .verticalScroll(rememberScrollState())
            .padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(
            text = stringResource(R.string.chat_detail_title),
            style = MaterialTheme.typography.headlineSmall,
        )
        Text(
            text = stringResource(R.string.chat_detail_placeholder),
            style = MaterialTheme.typography.bodyMedium,
        )
        OutlinedButton(onClick = onBack) {
            Text(text = stringResource(R.string.chat_detail_back))
        }
    }
}
