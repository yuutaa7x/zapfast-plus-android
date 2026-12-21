package rocks.zapfast.android.ui.accounts

import android.app.Application
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import rocks.zapfast.android.data.AccountRepository
import rocks.zapfast.android.data.AppSession
import rocks.zapfast.android.data.SessionRepository
import rocks.zapfast.android.rust.AccountSummary
import rocks.zapfast.android.rust.PairingView
import rocks.zapfast.android.rust.SessionEvent
import rocks.zapfast.android.rust.SessionEventKind
import rocks.zapfast.android.service.ServiceController
import rocks.zapfast.android.service.ServiceState
import rocks.zapfast.android.service.ServiceStatus

data class AccountsUiState(
    val loading: Boolean = true,
    val busy: Boolean = false,
    val accounts: List<AccountSummary> = emptyList(),
    val error: String? = null,
    val serviceStatus: ServiceStatus = ServiceStatus(),
    val pairing: Map<String, PairingView> = emptyMap(),
)

class AccountsViewModel(application: Application) : AndroidViewModel(application) {
    private val app = application
    private val repository = AccountRepository(application)
    private val _state = MutableStateFlow(AccountsUiState())
    val state: StateFlow<AccountsUiState> = _state.asStateFlow()
    private var sessionRepository: SessionRepository? = null
    private var eventJob: kotlinx.coroutines.Job? = null

    init {
        observeService()
        viewModelScope.launch {
            _state.update { it.copy(loading = true, error = null) }
            try {
                val accounts = withContext(Dispatchers.IO) { repository.listAccounts() }
                _state.update { it.copy(loading = false, accounts = accounts) }
                startServiceIfStopped(accounts)
            } catch (error: Exception) {
                _state.update {
                    it.copy(loading = false, error = error.safeMessage())
                }
            }
        }
    }

    fun refresh() {
        viewModelScope.launch { refreshAccounts(showLoading = true) }
    }

    fun addAccount(displayName: String) {
        mutate { repository.addAccount(displayName) }
    }

    fun selectAccount(accountId: String) {
        mutate { repository.switchAccount(accountId) }
    }

    fun removeAccount(accountId: String) {
        mutate { AppSession.removeAccount(app, accountId) }
        _state.update { state -> state.copy(pairing = state.pairing.filterKeys { key -> key != accountId }) }
    }

    fun connectAccount(accountId: String) {
        if (_state.value.busy) return
        viewModelScope.launch {
            _state.update { it.copy(busy = true, error = null) }
            try {
                val accounts = withContext(Dispatchers.IO) {
                    val repo = AppSession.start(app)
                    startEventCollection(repo)
                    sessionRepository = repo
                    repo.connect(accountId)
                    repository.listAccounts()
                }
                _state.update { it.copy(loading = false, busy = false, accounts = accounts) }
                startServiceIfStopped(accounts)
            } catch (error: Exception) {
                _state.update {
                    it.copy(busy = false, error = error.safeMessage())
                }
            }
        }
    }

    fun disconnectAccount(accountId: String) {
        mutate {
            try {
                (sessionRepository ?: AppSession.start(app)).disconnect(accountId)
            } catch (_: Exception) {
            }
        }
    }

    private fun startEventCollection(repo: SessionRepository) {
        if (eventJob?.isActive == true) return
        eventJob = viewModelScope.launch {
            repo.events.collect { event -> handleSessionEvent(event) }
        }
    }

    private suspend fun handleSessionEvent(event: SessionEvent) {
        if (event.kind == SessionEventKind.ACCOUNT_REMOVED) {
            _state.update { state ->
                state.copy(pairing = state.pairing.filterKeys { key -> key != event.accountId })
            }
        }
        val pairing = event.pairing
        if (event.kind == SessionEventKind.LINK_CHANGED && pairing != null) {
            _state.update { state ->
                state.copy(pairing = state.pairing + (event.accountId to pairing))
            }
        }
        if (!_state.value.busy) {
            refreshAccounts(showLoading = false)
        }
    }

    fun startService() {
        ServiceController.start(app)
    }

    fun stopService() {
        ServiceController.stop(app)
    }

    private fun observeService() {
        viewModelScope.launch {
            ServiceController.status.collect { status ->
                _state.update { it.copy(serviceStatus = status) }
            }
        }
        viewModelScope.launch {
            ServiceController.events.collect { event ->
                handleSessionEvent(event)
            }
        }
    }

    private suspend fun refreshAccounts(showLoading: Boolean) {
        if (showLoading) {
            _state.update { it.copy(loading = true, error = null) }
        }
        try {
            val accounts = withContext(Dispatchers.IO) { repository.listAccounts() }
            _state.update { it.copy(loading = false, accounts = accounts) }
        } catch (error: Exception) {
            _state.update {
                it.copy(loading = false, busy = false, error = error.safeMessage())
            }
        }
    }

    private fun mutate(action: () -> Unit) {
        if (_state.value.busy) return
        viewModelScope.launch {
            _state.update { it.copy(busy = true, error = null) }
            try {
                val accounts = withContext(Dispatchers.IO) {
                    action()
                    repository.listAccounts()
                }
                _state.update {
                    it.copy(loading = false, busy = false, accounts = accounts)
                }
                startServiceIfStopped(accounts)
            } catch (error: Exception) {
                _state.update {
                    it.copy(busy = false, error = error.safeMessage())
                }
            }
        }
    }

    private fun startServiceIfStopped(accounts: List<AccountSummary>) {
        if (accounts.isNotEmpty() &&
            ServiceController.status.value.state == ServiceState.STOPPED
        ) {
            ServiceController.start(app)
        }
    }
}

private fun Throwable.safeMessage(): String =
    message?.takeIf { it.isNotBlank() } ?: javaClass.simpleName
