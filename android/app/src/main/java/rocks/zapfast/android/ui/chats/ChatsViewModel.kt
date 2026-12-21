package rocks.zapfast.android.ui.chats

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.Job
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import rocks.zapfast.android.data.ChatRepository
import rocks.zapfast.android.rust.MessageView
import rocks.zapfast.android.rust.SessionEventKind
import rocks.zapfast.android.service.ServiceController

data class ChatsUiState(
    val chats: List<rocks.zapfast.android.rust.ChatSummary> = emptyList(),
    val selectedChatId: String? = null,
    val messages: List<MessageView> = emptyList(),
    val loading: Boolean = false,
    val error: String? = null,
)

class ChatsViewModel(application: Application) : AndroidViewModel(application) {
    private val repository = ChatRepository(application)
    private val _state = MutableStateFlow(ChatsUiState())
    val state: StateFlow<ChatsUiState> = _state.asStateFlow()

    private var activeAccountId: String? = null
    private var loadChatsJob: Job? = null
    private var loadMessagesJob: Job? = null

    init {
        viewModelScope.launch {
            ServiceController.events.collect { event ->
                val active = activeAccountId ?: return@collect
                if (event.accountId != active) return@collect
                if (event.kind in chatEventKinds) {
                    loadChats()
                    _state.value.selectedChatId?.let { loadMessages(it) }
                }
            }
        }
    }

    fun setActiveAccount(accountId: String?) {
        if (activeAccountId == accountId) return
        activeAccountId = accountId
        _state.value = ChatsUiState(loading = accountId != null)
        if (accountId != null) loadChats()
    }

    fun openChat(chatId: String) {
        _state.update { it.copy(selectedChatId = chatId, messages = emptyList()) }
        loadMessages(chatId)
    }

    fun closeChat() {
        _state.update { it.copy(selectedChatId = null, messages = emptyList()) }
    }

    fun refresh() {
        loadChats()
        _state.value.selectedChatId?.let { loadMessages(it) }
    }

    private fun loadChats() {
        val accountId = activeAccountId ?: return
        loadChatsJob?.cancel()
        loadChatsJob = viewModelScope.launch {
            _state.update { it.copy(loading = true, error = null) }
            try {
                val chats = withContext(Dispatchers.IO) { repository.chats(accountId) }
                _state.update { it.copy(loading = false, chats = chats) }
            } catch (error: Exception) {
                _state.update {
                    it.copy(loading = false, error = error.message ?: error.javaClass.simpleName)
                }
            }
        }
    }

    private fun loadMessages(chatId: String) {
        val accountId = activeAccountId ?: return
        loadMessagesJob?.cancel()
        loadMessagesJob = viewModelScope.launch {
            try {
                val messages = withContext(Dispatchers.IO) {
                    repository.messages(accountId, chatId)
                }
                _state.update { it.copy(messages = messages) }
            } catch (error: Exception) {
                _state.update {
                    it.copy(error = error.message ?: error.javaClass.simpleName)
                }
            }
        }
    }

    private companion object {
        val chatEventKinds = setOf(
            SessionEventKind.CHATS,
            SessionEventKind.CHAT_UPDATED,
            SessionEventKind.MESSAGES,
            SessionEventKind.INCOMING,
            SessionEventKind.MESSAGE_UPDATED,
            SessionEventKind.CHAT_REMOVED,
            SessionEventKind.CHAT_CLEARED,
        )
    }
}