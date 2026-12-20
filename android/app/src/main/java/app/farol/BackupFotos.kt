package app.farol

import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.content.ComponentName
import android.content.ContentUris
import android.content.Context
import android.content.SharedPreferences
import android.provider.MediaStore
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import org.json.JSONObject
import java.security.KeyStore
import java.util.concurrent.TimeUnit
import javax.crypto.Cipher
import javax.crypto.KeyGenerator
import javax.crypto.SecretKey
import javax.crypto.spec.GCMParameterSpec

/**
 * Peças compartilhadas entre a tela principal e o trabalho em
 * segundo plano: senha guardada cifrada, motor do backup de fotos
 * e agendamento do backup automático. Assim o backup manual e o
 * automático usam exatamente o mesmo caminho de envio.
 */

/** Senha lembrada, cifrada com chave AES-GCM do Android Keystore. */
object CofreSenha {
    private const val ALIAS_SENHA = "farol_senha"
    private const val CHAVE_SENHA_IV = "senha_iv"
    private const val CHAVE_SENHA = "senha_cifrada"

    private fun chaveSenha(): SecretKey {
        val cofre = KeyStore.getInstance("AndroidKeyStore").apply { load(null) }
        (cofre.getEntry(ALIAS_SENHA, null) as? KeyStore.SecretKeyEntry)?.let {
            return it.secretKey
        }
        val gerador = KeyGenerator.getInstance(
            KeyProperties.KEY_ALGORITHM_AES, "AndroidKeyStore"
        )
        gerador.init(
            KeyGenParameterSpec.Builder(
                ALIAS_SENHA,
                KeyProperties.PURPOSE_ENCRYPT or KeyProperties.PURPOSE_DECRYPT
            )
                .setBlockModes(KeyProperties.BLOCK_MODE_GCM)
                .setEncryptionPaddings(KeyProperties.ENCRYPTION_PADDING_NONE)
                .build()
        )
        return gerador.generateKey()
    }

    /** Devolve falso se não deu para guardar neste aparelho. */
    fun guardar(prefs: SharedPreferences, senha: String): Boolean {
        return try {
            val cifra = Cipher.getInstance("AES/GCM/NoPadding")
            cifra.init(Cipher.ENCRYPT_MODE, chaveSenha())
            val cifrada = cifra.doFinal(senha.toByteArray(Charsets.UTF_8))
            prefs.edit()
                .putString(CHAVE_SENHA_IV, Base64.encodeToString(cifra.iv, Base64.NO_WRAP))
                .putString(CHAVE_SENHA, Base64.encodeToString(cifrada, Base64.NO_WRAP))
                .apply()
            true
        } catch (e: Exception) {
            false
        }
    }

    /** Senha guardada, ou texto vazio se não houver ou não abrir. */
    fun ler(prefs: SharedPreferences): String {
        val iv = prefs.getString(CHAVE_SENHA_IV, null) ?: return ""
        val cifrada = prefs.getString(CHAVE_SENHA, null) ?: return ""
        return try {
            val cifra = Cipher.getInstance("AES/GCM/NoPadding")
            cifra.init(
                Cipher.DECRYPT_MODE, chaveSenha(),
                GCMParameterSpec(128, Base64.decode(iv, Base64.NO_WRAP))
            )
            String(cifra.doFinal(Base64.decode(cifrada, Base64.NO_WRAP)), Charsets.UTF_8)
        } catch (e: Exception) {
            ""
        }
    }

    fun apagar(prefs: SharedPreferences) {
        prefs.edit().remove(CHAVE_SENHA_IV).remove(CHAVE_SENHA).apply()
    }
}

/**
 * Motor do backup de fotos, usado pelo botão manual e pelo
 * trabalho automático. Destino fixo /DATA/BackupFotos no
 * servidor. Os ids do MediaStore já enviados ficam nas
 * preferências, então cada rodada manda só o que falta. Limite
 * de segurança: no máximo 50 fotos por rodada, das mais recentes
 * para as mais antigas. Roda fora da tela principal; quem chama
 * fornece o comando síncrono do núcleo já conectado.
 */
object BackupFotos {
    const val PASTA = "/DATA/BackupFotos"
    const val LIMITE_RODADA = 50
    const val LIMITE_ENVIO = 200 * 1024 * 1024
    private const val CHAVE_FOTOS_ENVIADAS = "fotos_enviadas"

    data class Resultado(
        val enviadas: Int,
        val puladas: Int,
        val falhas: Int,
        val ultimoErro: String
    ) {
        fun resumo(contexto: Context): String {
            val ctx = Idioma.aplicar(contexto)
            val texto = StringBuilder()
            texto.append(ctx.getString(R.string.backup_resumo_enviadas, enviadas))
            if (puladas > 0) {
                texto.append(ctx.getString(R.string.backup_resumo_ja_estavam, puladas))
            }
            if (falhas > 0) {
                texto.append(ctx.getString(R.string.backup_resumo_falhas, falhas))
            }
            texto.append(ctx.getString(R.string.backup_resumo_pasta, PASTA))
            if (falhas > 0 && ultimoErro.isNotEmpty()) {
                texto.append(
                    ctx.getString(
                        R.string.backup_resumo_ultimo_erro,
                        TextosNucleo.traduzir(ctx, ultimoErro)
                    )
                )
            }
            if (enviadas >= LIMITE_RODADA) {
                texto.append(ctx.getString(R.string.backup_resumo_limite))
            }
            return texto.toString()
        }
    }

    private data class Foto(val id: Long, val nome: String)

    fun executar(
        context: Context,
        prefs: SharedPreferences,
        comandoSync: (JSONObject) -> JSONObject,
        aoProgresso: (String) -> Unit = {}
    ): Resultado {
        // Textos no idioma escolhido, também no trabalho em
        // segundo plano, que não passa pela tela principal.
        val ctx = Idioma.aplicar(context)
        var enviadas = 0
        var puladas = 0
        var falhas = 0
        var ultimoErro = ""
        try {
            val jaEnviadas = prefs.getStringSet(CHAVE_FOTOS_ENVIADAS, emptySet())
                ?.toMutableSet() ?: mutableSetOf()
            val pendentes = mutableListOf<Foto>()
            val colunas = arrayOf(
                MediaStore.Images.Media._ID,
                MediaStore.Images.Media.DISPLAY_NAME
            )
            ctx.contentResolver.query(
                MediaStore.Images.Media.EXTERNAL_CONTENT_URI,
                colunas, null, null,
                MediaStore.Images.Media.DATE_ADDED + " DESC"
            )?.use { cursor ->
                val colId = cursor.getColumnIndexOrThrow(MediaStore.Images.Media._ID)
                val colNome = cursor.getColumnIndex(MediaStore.Images.Media.DISPLAY_NAME)
                while (cursor.moveToNext() && pendentes.size < LIMITE_RODADA) {
                    val id = cursor.getLong(colId)
                    if (id.toString() in jaEnviadas) {
                        puladas++
                        continue
                    }
                    val nome = if (colNome >= 0) cursor.getString(colNome) else null
                    pendentes.add(
                        Foto(id, nome ?: ctx.getString(R.string.foto_nome_padrao, id))
                    )
                }
            }
            pendentes.forEachIndexed { indice, foto ->
                aoProgresso(
                    ctx.getString(
                        R.string.enviando_foto,
                        indice + 1,
                        pendentes.size,
                        foto.nome
                    )
                )
                try {
                    val uri = ContentUris.withAppendedId(
                        MediaStore.Images.Media.EXTERNAL_CONTENT_URI, foto.id
                    )
                    val bytes = ctx.contentResolver.openInputStream(uri)?.use {
                        it.readBytes()
                    } ?: throw IllegalStateException(ctx.getString(R.string.nao_deu_ler_foto))
                    if (bytes.size > LIMITE_ENVIO) {
                        throw IllegalStateException(ctx.getString(R.string.foto_grande_demais))
                    }
                    comandoSync(
                        JSONObject().put("cmd", "upload")
                            .put("dir", PASTA)
                            .put("filename", foto.nome)
                            .put("base64", Base64.encodeToString(bytes, Base64.NO_WRAP))
                    )
                    jaEnviadas.add(foto.id.toString())
                    prefs.edit().putStringSet(CHAVE_FOTOS_ENVIADAS, jaEnviadas).apply()
                    enviadas++
                } catch (e: Exception) {
                    falhas++
                    ultimoErro = e.message ?: ctx.getString(R.string.erro_desconhecido)
                }
            }
        } catch (e: Exception) {
            falhas++
            ultimoErro = e.message ?: ctx.getString(R.string.erro_desconhecido)
        }
        return Resultado(enviadas, puladas, falhas, ultimoErro)
    }
}

/**
 * Agendamento do backup automático com o JobScheduler do Android:
 * a cada 6 horas, com qualquer rede, e só com o aparelho
 * carregando se o usuário pedir. Persistido, então continua
 * valendo depois de reiniciar o aparelho.
 */
object BackupAutomatico {
    const val CHAVE_ATIVO = "backup_automatico"
    const val CHAVE_CARREGANDO = "backup_so_carregando"
    private const val JOB_ID = 1001

    fun agendar(context: Context, soCarregando: Boolean): Boolean {
        val agendador = context.getSystemService(JobScheduler::class.java) ?: return false
        val info = JobInfo.Builder(
            JOB_ID,
            ComponentName(context, BackupFotosJobService::class.java)
        )
            .setPeriodic(TimeUnit.HOURS.toMillis(6))
            .setRequiredNetworkType(JobInfo.NETWORK_TYPE_ANY)
            .setRequiresCharging(soCarregando)
            .setPersisted(true)
            .build()
        return agendador.schedule(info) == JobScheduler.RESULT_SUCCESS
    }

    fun cancelar(context: Context) {
        context.getSystemService(JobScheduler::class.java)?.cancel(JOB_ID)
    }
}

/**
 * Trabalho em segundo plano do backup automático. Lê endereços,
 * usuário e a senha guardada cifrada, entra no núcleo Rust numa
 * sessão própria e envia as fotos novas com o mesmo motor do
 * backup manual. Sem senha guardada, sem usuário ou sem endereço,
 * termina quieto, sem erro: o ajuste na tela explica o que falta.
 */
class BackupFotosJobService : JobService() {

    @Volatile
    private var parar = false

    override fun onStartJob(params: JobParameters?): Boolean {
        parar = false
        Thread {
            var precisaRepetir = false
            try {
                rodar()
            } catch (e: Exception) {
                // Falha de rede ou de login: tenta de novo na
                // próxima janela, sem incomodar o usuário.
                precisaRepetir = !parar
            }
            jobFinished(params, precisaRepetir)
        }.start()
        return true
    }

    override fun onStopJob(params: JobParameters?): Boolean {
        parar = true
        // Pede nova tentativa quando as condições voltarem.
        return true
    }

    private fun rodar() {
        val prefs = getSharedPreferences("farol", Context.MODE_PRIVATE)
        if (!prefs.getBoolean(BackupAutomatico.CHAVE_ATIVO, false)) return
        val local = prefs.getString("local_addr", "") ?: ""
        val tailscale = prefs.getString("tailscale_addr", "") ?: ""
        val usuario = prefs.getString("username", "") ?: ""
        val senha = CofreSenha.ler(prefs)
        if (senha.isEmpty() || usuario.isEmpty() ||
            (local.isEmpty() && tailscale.isEmpty())
        ) {
            return
        }
        val sessao = try {
            RustCore.nativeCreate()
        } catch (e: UnsatisfiedLinkError) {
            return
        }
        if (sessao == 0L) return
        try {
            comandoSync(
                sessao,
                JSONObject().put("cmd", "login")
                    .put("local_addr", local)
                    .put("tailscale_addr", tailscale)
                    .put("username", usuario)
                    .put("password", senha)
            )
            if (!parar) {
                BackupFotos.executar(this, prefs, { cmd -> comandoSync(sessao, cmd) })
            }
            try {
                comandoSync(sessao, JSONObject().put("cmd", "logout"))
            } catch (e: Exception) {
                // Sair é cortesia; a sessão morre logo abaixo.
            }
        } finally {
            RustCore.nativeDestroy(sessao)
        }
    }

    private fun comandoSync(sessao: Long, cmd: JSONObject): JSONObject {
        val raw = RustCore.nativeCommand(sessao, cmd.toString())
        val resp = try {
            JSONObject(raw ?: "{}")
        } catch (e: Exception) {
            throw IllegalStateException(
                Idioma.aplicar(this).getString(R.string.resposta_ilegivel_nucleo)
            )
        }
        if (!resp.optBoolean("ok")) {
            throw IllegalStateException(
                TextosNucleo.traduzir(
                    this,
                    resp.optString(
                        "error",
                        Idioma.aplicar(this).getString(R.string.algo_deu_errado)
                    )
                )
            )
        }
        return resp.optJSONObject("data") ?: JSONObject()
    }
}
