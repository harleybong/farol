package app.farol

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInstaller
import android.widget.Toast

/**
 * Recebe o resultado da instalação da atualização pedida pelo
 * Farol. Quando o Android precisa da confirmação da pessoa, abre
 * a janela do instalador do sistema. Nada é instalado em silêncio.
 */
class InstaladorAtualizacaoReceiver : BroadcastReceiver() {

    override fun onReceive(contexto: Context, intencao: Intent) {
        val estado = intencao.getIntExtra(
            PackageInstaller.EXTRA_STATUS,
            PackageInstaller.STATUS_FAILURE
        )
        when (estado) {
            PackageInstaller.STATUS_PENDING_USER_ACTION -> {
                val confirmacao = intencao.getParcelableExtra<Intent>(
                    Intent.EXTRA_INTENT
                )
                if (confirmacao != null) {
                    confirmacao.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                    contexto.startActivity(confirmacao)
                } else {
                    Toast.makeText(
                        contexto,
                        "Não deu para abrir a confirmação da instalação.",
                        Toast.LENGTH_LONG
                    ).show()
                }
            }
            PackageInstaller.STATUS_SUCCESS -> Toast.makeText(
                contexto,
                "Farol atualizado.",
                Toast.LENGTH_LONG
            ).show()
            else -> {
                val detalhe = intencao.getStringExtra(
                    PackageInstaller.EXTRA_STATUS_MESSAGE
                )
                Toast.makeText(
                    contexto,
                    if (detalhe.isNullOrEmpty()) {
                        "A instalação da atualização não foi concluída."
                    } else {
                        "A instalação da atualização não foi concluída: $detalhe"
                    },
                    Toast.LENGTH_LONG
                ).show()
            }
        }
    }

    companion object {
        const val ACAO = "app.farol.INSTALACAO_ATUALIZACAO"
    }
}
