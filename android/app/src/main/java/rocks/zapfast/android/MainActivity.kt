package rocks.zapfast.android

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.viewModels
import androidx.compose.material3.MaterialTheme
import rocks.zapfast.android.ui.ZapFastApp
import rocks.zapfast.android.ui.accounts.AccountsViewModel

class MainActivity : ComponentActivity() {
    private val accountsViewModel: AccountsViewModel by viewModels()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        setContent {
            MaterialTheme {
                ZapFastApp(accountsViewModel)
            }
        }
    }
}
