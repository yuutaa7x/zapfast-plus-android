package rocks.zapfast.android.ui

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBar
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import rocks.zapfast.android.R
import androidx.compose.runtime.LaunchedEffect
import rocks.zapfast.android.ui.accounts.AccountsScreen
import rocks.zapfast.android.ui.accounts.AccountsViewModel
import rocks.zapfast.android.ui.chats.ChatDetailScreen
import rocks.zapfast.android.ui.chats.ChatListScreen
import rocks.zapfast.android.ui.chats.ChatsViewModel
import rocks.zapfast.android.ui.settings.SettingsScreen

private enum class AppTab(val labelRes: Int) {
    Chats(R.string.tab_chats),
    Accounts(R.string.tab_accounts),
    Settings(R.string.tab_settings),
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ZapFastApp(
    viewModel: AccountsViewModel,
    chatsViewModel: ChatsViewModel,
    notificationPermissionGranted: Boolean,
    onRequestNotificationPermission: () -> Unit,
) {
    val state by viewModel.state.collectAsState()
    val chatsState by chatsViewModel.state.collectAsState()
    val activeAccount = state.accounts.firstOrNull { it.active }
    LaunchedEffect(activeAccount?.id) {
        chatsViewModel.setActiveAccount(activeAccount?.id)
    }
    var tabName by rememberSaveable { mutableStateOf(AppTab.Chats.name) }
    val tab = AppTab.valueOf(tabName)
    var showChatDetail by rememberSaveable { mutableStateOf(false) }
    val selectedChat = chatsState.chats.firstOrNull { it.id == chatsState.selectedChatId }

    BackHandler(enabled = showChatDetail || tab != AppTab.Chats) {
        if (showChatDetail) {
            showChatDetail = false
        } else {
            tabName = AppTab.Chats.name
        }
    }

    Scaffold(
        topBar = {
            TopAppBar(
                title = {
                    Column {
                        Text(
                            text = stringResource(R.string.app_name),
                            style = MaterialTheme.typography.titleMedium,
                        )
                        Text(
                            text = if (activeAccount == null) {
                                stringResource(R.string.topbar_no_account)
                            } else {
                                stringResource(
                                    R.string.topbar_active_account,
                                    activeAccount.displayName,
                                )
                            },
                            style = MaterialTheme.typography.bodySmall,
                        )
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.surfaceVariant,
                ),
            )
        },
        bottomBar = {
            Surface(tonalElevation = 3.dp) {
                Row(
                    modifier = Modifier.fillMaxWidth().navigationBarsPadding(),
                    horizontalArrangement = Arrangement.SpaceEvenly,
                ) {
                    AppTab.entries.forEach { entry ->
                        TextButton(
                            onClick = {
                                tabName = entry.name
                                showChatDetail = false
                            },
                        ) {
                            val selected = entry == tab
                            Text(
                                text = stringResource(entry.labelRes),
                                color = if (selected) {
                                    MaterialTheme.colorScheme.primary
                                } else {
                                    MaterialTheme.colorScheme.onSurfaceVariant
                                },
                                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                            )
                        }
                    }
                }
            }
        },
    ) { innerPadding ->
        Box(modifier = Modifier.fillMaxSize().padding(innerPadding)) {
            if (showChatDetail) {
                ChatDetailScreen(
                    chat = selectedChat,
                    messages = chatsState.messages,
                    onBack = { showChatDetail = false },
                )
            } else {
                when (tab) {
                    AppTab.Chats -> ChatListScreen(
                        activeAccountName = activeAccount?.displayName,
                        chats = chatsState.chats,
                        loading = chatsState.loading,
                        error = chatsState.error,
                        onOpenChat = { chatId ->
                            chatsViewModel.openChat(chatId)
                            showChatDetail = true
                        },
                        onRefresh = chatsViewModel::refresh,
                    )
                    AppTab.Accounts ->                     AccountsScreen(
                        state = state,
                        onAdd = viewModel::addAccount,
                        onSelect = viewModel::selectAccount,
                        onRemove = viewModel::removeAccount,
                        onRefresh = viewModel::refresh,
                        onConnect = viewModel::connectAccount,
                        onDisconnect = viewModel::disconnectAccount,
                    )
                    AppTab.Settings -> SettingsScreen(
                        serviceStatus = state.serviceStatus,
                        hasAccounts = state.accounts.isNotEmpty(),
                        notificationPermissionGranted = notificationPermissionGranted,
                        onStartService = viewModel::startService,
                        onStopService = viewModel::stopService,
                        onRequestNotificationPermission = onRequestNotificationPermission,
                    )
                }
            }
        }
    }
}
