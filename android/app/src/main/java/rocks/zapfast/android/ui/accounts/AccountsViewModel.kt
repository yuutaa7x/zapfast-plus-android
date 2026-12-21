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
import rocks.zapfast.android.rust.AccountSummary

data class AccountsUiState(
    val loading: Boolean = true,
    val busy: Boolean = false,
    val accounts: List<AccountSummary> = emptyList(),
    val error: String? = null,
)

class AccountsViewModel(application: Application) : AndroidViewModel(application) {
    private val repository = AccountRepository(application)
    private val _state = MutableStateFlow(AccountsUiState())
    val state: StateFlow<AccountsUiState> = _state.asStateFlow()

    init {
        refresh()
    }

    fun refresh() {
        viewModelScope.launch {
            _state.update { it.copy(loading = true, error = null) }
            try {
                val accounts = withContext(Dispatchers.IO) { repository.listAccounts() }
                _state.update { it.copy(loading = false, busy = false, accounts = accounts) }
            } catch (error: Exception) {
                _state.update {
                    it.copy(loading = false, busy = false, error = error.safeMessage())
                }
            }
        }
    }

    fun addAccount(displayName: String) {
        mutate { repository.addAccount(displayName) }
    }

    fun selectAccount(accountId: String) {
        mutate { repository.switchAccount(accountId) }
    }


    fun removeAccount(accountId: String) {
        mutate { repository.removeAccount(accountId) }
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
            } catch (error: Exception) {
                _state.update {
                    it.copy(busy = false, error = error.safeMessage())
                }
            }
        }
    }
}

private fun Throwable.safeMessage(): String =
    message?.takeIf { it.isNotBlank() } ?: javaClass.simpleName
