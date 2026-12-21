package rocks.zapfast.android.ui.chats

import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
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
import rocks.zapfast.android.rust.ChatSummary
import rocks.zapfast.android.rust.MessageView

@Composable
fun ChatListScreen(
    activeAccountName: String?,
    chats: List<ChatSummary>,
    loading: Boolean,
    error: String?,
    onOpenChat: (String) -> Unit,
    onRefresh: () -> Unit,
) {
    Column(
        modifier = Modifier.fillMaxSize().padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text(text = stringResource(R.string.chats_title), style = MaterialTheme.typography.headlineSmall)
        Text(
            text = if (activeAccountName == null) {
                stringResource(R.string.chats_no_active)
            } else {
                stringResource(R.string.chats_active_account, activeAccountName)
            },
            style = MaterialTheme.typography.titleSmall,
        )
        if (loading) {
            Text(text = stringResource(R.string.accounts_loading), style = MaterialTheme.typography.bodyMedium)
        }
        error?.let {
            Text(text = it, color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.bodyMedium)
        }
        OutlinedButton(onClick = onRefresh) {
            Text(text = stringResource(R.string.accounts_refresh))
        }
        LazyColumn(verticalArrangement = Arrangement.spacedBy(8.dp)) {
            items(chats, key = { it.id }) { chat ->
                OutlinedButton(
                    onClick = { onOpenChat(chat.id) },
                    modifier = Modifier.fillMaxWidth(),
                ) {
                    Column(modifier = Modifier.fillMaxWidth()) {
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                        ) {
                            Text(text = chat.name, style = MaterialTheme.typography.titleMedium)
                            Text(text = "${chat.unread}", style = MaterialTheme.typography.labelMedium)
                        }
                        chat.lastMessage?.let { Text(text = it, style = MaterialTheme.typography.bodySmall) }
                    }
                }
            }
        }
        if (chats.isEmpty() && !loading) {
            Text(text = stringResource(R.string.chats_placeholder), style = MaterialTheme.typography.bodyMedium)
        }
    }
}

@Composable
fun ChatDetailScreen(
    chat: ChatSummary?,
    messages: List<MessageView>,
    onBack: () -> Unit,
) {
    Column(
        modifier = Modifier.fillMaxSize().padding(16.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        OutlinedButton(onClick = onBack) {
            Text(text = stringResource(R.string.chat_detail_back))
        }
        Text(
            text = chat?.name ?: stringResource(R.string.chat_detail_title),
            style = MaterialTheme.typography.headlineSmall,
        )
        Column(
            modifier = Modifier.weight(1f).verticalScroll(rememberScrollState()),
            verticalArrangement = Arrangement.spacedBy(8.dp),
        ) {
            messages.forEach { message ->
                Text(
                    text = (if (message.fromMe) "You" else message.senderName ?: message.sender) +
                        ": " + message.text,
                    style = MaterialTheme.typography.bodyMedium,
                )
            }
            if (messages.isEmpty()) {
                Text(text = stringResource(R.string.chat_detail_placeholder), style = MaterialTheme.typography.bodyMedium)
            }
        }
    }
}