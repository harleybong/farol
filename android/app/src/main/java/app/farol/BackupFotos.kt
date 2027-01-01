package app.farol

import android.app.job.JobInfo
import android.app.job.JobParameters
import android.app.job.JobScheduler
import android.app.job.JobService
import android.content.ComponentName
import android.content.ContentUris
import android.content.Context
import android.content.SharedPreferences
import android.os.Bundle
import android.provider.MediaStore
import android.security.keystore.KeyGenParameterSpec
import android.security.keystore.KeyProperties
import android.util.Base64
import android.util.Log
import org.json.JSONObject
import java.io.ByteArrayOutputStream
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
 * servidor. Limite de segurança: no máximo 50 fotos por rodada,
 * das mais recentes para as mais antigas, como antes.
 *
 * Eficiência, sem mudar o comportamento visível:
 * marca d'água persistida (data e id da foto mais nova já
 * sincronizada) faz a consulta ao MediaStore pedir só o que
 * entrou depois dela, com seleção e limite no provedor, em vez
 * de varrer a biblioteca inteira a cada rodada. Quando a rodada
 * para no limite de 50, um cursor persistido retoma a descida
 * de onde parou, sem revarrer as já enviadas acima dele, e a
 * marca só avança quando a descida alcança a marca anterior.
 * Foto que falha entra numa lista de nova tentativa com teto
 * de tentativas, para a marca poder passar por ela sem perdê-la.
 * As gravações nas preferências vão em lote, a cada 10 fotos e
 * no fim, numa escrita só com todos os registros, em vez de uma
 * escrita por foto copiando o conjunto inteiro. Poda: ao fechar
 * uma sincronização, saem os registros de enviadas até a marca
 * e os legados sem data, e os conjuntos têm teto de tamanho.
 * Roda fora da tela principal; quem chama fornece o comando
 * síncrono do núcleo já conectado.
 */
object BackupFotos {
    const val PASTA = "/DATA/BackupFotos"
    const val LIMITE_RODADA = 50
    const val LIMITE_ENVIO = 200 * 1024 * 1024
    private const val CHAVE_FOTOS_ENVIADAS = "fotos_enviadas"
    private const val CHAVE_NOVA_TENTATIVA = "fotos_nova_tentativa"
    private const val CHAVE_MARCA_DATA = "backup_marca_data"
    private const val CHAVE_MARCA_ID = "backup_marca_id"
    private const val CHAVE_CURSOR_DATA = "backup_cursor_data"
    private const val CHAVE_CURSOR_ID = "backup_cursor_id"
    private const val CHAVE_TETO_DATA = "backup_teto_data"
    private const val CHAVE_TETO_ID = "backup_teto_id"
    const val CHAVE_ULTIMA_FOTO = "backup_ultima_foto"
    const val CHAVE_ULTIMA_FOTO_HORA = "backup_ultima_foto_hora"
    const val CHAVE_ULTIMO_SUCESSO = "backup_ultimo_sucesso"
    private const val LIMITE_VARREDURA = 5000
    private const val LOTE_GRAVACAO = 10
    private const val TETO_REGISTROS = 10000
    private const val TETO_NOVA_TENTATIVA = 500
    private const val MAX_TENTATIVAS = 8

    data class Resultado(
        val enviadas: Int,
        val puladas: Int,
        val falhas: Int,
        val ultimoErro: String,
        val continua: Boolean = false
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
            if (enviadas >= LIMITE_RODADA || continua) {
                texto.append(ctx.getString(R.string.backup_resumo_limite))
            }
            return texto.toString()
        }
    }

    private data class Foto(val id: Long, val nome: String, val data: Long)
    private data class Marca(val data: Long, val id: Long)
    private data class NovaTentativa(val tentativas: Int, val data: Long)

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
        var continua = false
        var ultimaFotoEnviada = ""
        var consultas = 0
        var linhasVistas = 0
        var gravacoes = 0
        try {
            // Registros de enviadas como id:data. O formato
            // antigo era só o id, sem data, e continua lido.
            val jaEnviadas = LinkedHashMap<Long, Long>()
            prefs.getStringSet(CHAVE_FOTOS_ENVIADAS, emptySet())
                ?.forEach { registro ->
                    val id = registro.substringBefore(':').toLongOrNull()
                    if (id != null) {
                        jaEnviadas[id] =
                            registro.substringAfter(':', "0").toLongOrNull() ?: 0L
                    }
                }
            val novaTentativa = LinkedHashMap<Long, NovaTentativa>()
            prefs.getStringSet(CHAVE_NOVA_TENTATIVA, emptySet())
                ?.forEach { registro ->
                    val partes = registro.split(':')
                    val id = partes.getOrNull(0)?.toLongOrNull()
                    if (id != null) {
                        novaTentativa[id] = NovaTentativa(
                            partes.getOrNull(1)?.toIntOrNull() ?: 1,
                            partes.getOrNull(2)?.toLongOrNull() ?: 0L
                        )
                    }
                }
            var marca = Marca(
                prefs.getLong(CHAVE_MARCA_DATA, 0L),
                prefs.getLong(CHAVE_MARCA_ID, 0L)
            )
            fun marcaGuardada(chaveData: String, chaveId: String): Marca? {
                val data = prefs.getLong(chaveData, 0L)
                val id = prefs.getLong(chaveId, 0L)
                return if (data == 0L && id == 0L) null else Marca(data, id)
            }
            var cursor = marcaGuardada(CHAVE_CURSOR_DATA, CHAVE_CURSOR_ID)
            var teto = marcaGuardada(CHAVE_TETO_DATA, CHAVE_TETO_ID)
            if (cursor == null) teto = null

            // Uma escrita só com todos os registros, em lote.
            fun persistir() {
                gravacoes++
                prefs.edit()
                    .putStringSet(
                        CHAVE_FOTOS_ENVIADAS,
                        jaEnviadas.entries.mapTo(HashSet()) {
                            "${it.key}:${it.value}"
                        }
                    )
                    .putStringSet(
                        CHAVE_NOVA_TENTATIVA,
                        novaTentativa.entries.mapTo(HashSet()) {
                            "${it.key}:${it.value.tentativas}:${it.value.data}"
                        }
                    )
                    .putLong(CHAVE_MARCA_DATA, marca.data)
                    .putLong(CHAVE_MARCA_ID, marca.id)
                    .putLong(CHAVE_CURSOR_DATA, cursor?.data ?: 0L)
                    .putLong(CHAVE_CURSOR_ID, cursor?.id ?: 0L)
                    .putLong(CHAVE_TETO_DATA, teto?.data ?: 0L)
                    .putLong(CHAVE_TETO_ID, teto?.id ?: 0L)
                    .apply()
            }

            val pendentes = mutableListOf<Foto>()
            val colunas = arrayOf(
                MediaStore.Images.Media._ID,
                MediaStore.Images.Media.DISPLAY_NAME,
                MediaStore.Images.Media.DATE_ADDED
            )
            // Primeiro as que falharam antes, dentro do limite
            // da rodada. Id que sumiu do aparelho sai da lista.
            if (novaTentativa.isNotEmpty()) {
                val ids = novaTentativa.keys.take(LIMITE_RODADA)
                consultas++
                val achados = HashSet<Long>()
                ctx.contentResolver.query(
                    MediaStore.Images.Media.EXTERNAL_CONTENT_URI,
                    colunas,
                    "${MediaStore.Images.Media._ID} IN " +
                        ids.joinToString(",", "(", ")") { "?" },
                    ids.map { it.toString() }.toTypedArray(),
                    null
                )?.use { resultado ->
                    val colId = resultado.getColumnIndexOrThrow(
                        MediaStore.Images.Media._ID
                    )
                    val colNome = resultado.getColumnIndex(
                        MediaStore.Images.Media.DISPLAY_NAME
                    )
                    val colData = resultado.getColumnIndex(
                        MediaStore.Images.Media.DATE_ADDED
                    )
                    while (resultado.moveToNext()) {
                        linhasVistas++
                        val id = resultado.getLong(colId)
                        achados.add(id)
                        val nome = if (colNome >= 0) {
                            resultado.getString(colNome)
                        } else {
                            null
                        }
                        pendentes.add(
                            Foto(
                                id,
                                nome ?: ctx.getString(
                                    R.string.foto_nome_padrao, id
                                ),
                                if (colData >= 0) resultado.getLong(colData)
                                else 0L
                            )
                        )
                    }
                }
                ids.forEach { id ->
                    if (id !in achados) novaTentativa.remove(id)
                }
            }
            // Descida da marca para cima, retomando do cursor
            // quando a rodada anterior parou no limite.
            if (pendentes.size < LIMITE_RODADA) {
                val data = MediaStore.Images.Media.DATE_ADDED
                val idColuna = MediaStore.Images.Media._ID
                var selecao = "($data > ? OR ($data = ? AND $idColuna > ?))"
                val argumentos = mutableListOf(
                    marca.data.toString(),
                    marca.data.toString(),
                    marca.id.toString()
                )
                cursor?.let {
                    selecao += " AND ($data < ? OR ($data = ? AND $idColuna < ?))"
                    argumentos.add(it.data.toString())
                    argumentos.add(it.data.toString())
                    argumentos.add(it.id.toString())
                }
                consultas++
                var ultimoExaminado: Marca? = null
                var esgotou = false
                var linhasConsulta = 0
                ctx.contentResolver.query(
                    MediaStore.Images.Media.EXTERNAL_CONTENT_URI,
                    colunas,
                    Bundle().apply {
                        putString(
                            android.content.ContentResolver
                                .QUERY_ARG_SQL_SELECTION,
                            selecao
                        )
                        putStringArray(
                            android.content.ContentResolver
                                .QUERY_ARG_SQL_SELECTION_ARGS,
                            argumentos.toTypedArray()
                        )
                        putStringArray(
                            android.content.ContentResolver
                                .QUERY_ARG_SORT_COLUMNS,
                            arrayOf(data, idColuna)
                        )
                        putInt(
                            android.content.ContentResolver
                                .QUERY_ARG_SORT_DIRECTION,
                            android.content.ContentResolver
                                .QUERY_SORT_DIRECTION_DESCENDING
                        )
                        putInt(
                            android.content.ContentResolver.QUERY_ARG_LIMIT,
                            LIMITE_VARREDURA
                        )
                    },
                    null
                )?.use { resultado ->
                    val colId = resultado.getColumnIndexOrThrow(idColuna)
                    val colNome = resultado.getColumnIndex(
                        MediaStore.Images.Media.DISPLAY_NAME
                    )
                    val colData = resultado.getColumnIndex(data)
                    while (true) {
                        if (!resultado.moveToNext()) {
                            esgotou = true
                            break
                        }
                        linhasConsulta++
                        linhasVistas++
                        val id = resultado.getLong(colId)
                        val dataFoto =
                            if (colData >= 0) resultado.getLong(colData) else 0L
                        ultimoExaminado = Marca(dataFoto, id)
                        if (teto == null) teto = ultimoExaminado
                        val dataEnviada = jaEnviadas[id]
                        if (dataEnviada != null) {
                            if (dataEnviada == 0L) jaEnviadas[id] = dataFoto
                            puladas++
                            continue
                        }
                        if (id in novaTentativa) {
                            puladas++
                            continue
                        }
                        val nome = if (colNome >= 0) {
                            resultado.getString(colNome)
                        } else {
                            null
                        }
                        pendentes.add(
                            Foto(
                                id,
                                nome ?: ctx.getString(
                                    R.string.foto_nome_padrao, id
                                ),
                                dataFoto
                            )
                        )
                        if (pendentes.size >= LIMITE_RODADA) break
                    }
                }
                if (esgotou && linhasConsulta < LIMITE_VARREDURA) {
                    // Descida completa: a marca avança até o teto
                    // da sessão e os registros até ela são podados.
                    teto?.let { marca = it }
                    cursor = null
                    teto = null
                    val poda = jaEnviadas.entries.iterator()
                    while (poda.hasNext()) {
                        val registro = poda.next()
                        if (registro.value == 0L ||
                            registro.value < marca.data ||
                            (registro.value == marca.data &&
                                registro.key <= marca.id)
                        ) {
                            poda.remove()
                        }
                    }
                } else if (ultimoExaminado != null) {
                    cursor = ultimoExaminado
                    continua = true
                }
            } else {
                continua = true
            }

            var desdeGravacao = 0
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
                    // Leitura com teto: foto gigante não é lida
                    // inteira para a memória antes da recusa.
                    val bytes = ctx.contentResolver.openInputStream(uri)
                        ?.use { entrada ->
                            val saida = ByteArrayOutputStream()
                            val bloco = ByteArray(64 * 1024)
                            var total = 0
                            while (true) {
                                val lidos = entrada.read(bloco)
                                if (lidos < 0) break
                                total += lidos
                                if (total > LIMITE_ENVIO) {
                                    throw IllegalStateException(
                                        ctx.getString(
                                            R.string.foto_grande_demais
                                        )
                                    )
                                }
                                saida.write(bloco, 0, lidos)
                            }
                            saida.toByteArray()
                        }
                        ?: throw IllegalStateException(
                            ctx.getString(R.string.nao_deu_ler_foto)
                        )
                    comandoSync(
                        JSONObject().put("cmd", "upload")
                            .put("dir", PASTA)
                            .put("filename", foto.nome)
                            .put("base64", Base64.encodeToString(bytes, Base64.NO_WRAP))
                    )
                    jaEnviadas[foto.id] = foto.data
                    novaTentativa.remove(foto.id)
                    enviadas++
                    ultimaFotoEnviada = foto.nome
                } catch (e: Exception) {
                    falhas++
                    ultimoErro = e.message ?: ctx.getString(R.string.erro_desconhecido)
                    val tentativas =
                        (novaTentativa[foto.id]?.tentativas ?: 0) + 1
                    if (tentativas >= MAX_TENTATIVAS) {
                        // Poda da foto que nunca vai: sai da
                        // lista em vez de travar as próximas.
                        novaTentativa.remove(foto.id)
                    } else {
                        novaTentativa[foto.id] =
                            NovaTentativa(tentativas, foto.data)
                    }
                }
                desdeGravacao++
                if (desdeGravacao >= LOTE_GRAVACAO) {
                    persistir()
                    desdeGravacao = 0
                }
            }
            // Tetos de tamanho dos registros, poda dos mais
            // antigos, antes da gravação final do lote.
            if (jaEnviadas.size > TETO_REGISTROS) {
                val excedente = jaEnviadas.size - TETO_REGISTROS
                jaEnviadas.entries
                    .sortedBy { it.value }
                    .take(excedente)
                    .forEach { jaEnviadas.remove(it.key) }
            }
            while (novaTentativa.size > TETO_NOVA_TENTATIVA) {
                novaTentativa.remove(novaTentativa.keys.first())
            }
            persistir()
        } catch (e: Exception) {
            falhas++
            ultimoErro = e.message ?: ctx.getString(R.string.erro_desconhecido)
        }
        // Medição da rodada para conferir no aparelho: consultas
        // ao MediaStore, linhas vistas e gravações em lote.
        Log.i(
            "FarolBackup",
            "consultas=$consultas linhas=$linhasVistas " +
                "gravacoes=$gravacoes enviadas=$enviadas " +
                "puladas=$puladas falhas=$falhas continua=$continua"
        )
        // Última foto e último sucesso guardados no aparelho,
        // para os Ajustes mostrarem e avisarem atraso sem
        // depender de notificação.
        val agora = System.currentTimeMillis()
        val editor = prefs.edit()
        if (ultimaFotoEnviada.isNotEmpty()) {
            editor.putString(CHAVE_ULTIMA_FOTO, ultimaFotoEnviada)
            editor.putLong(CHAVE_ULTIMA_FOTO_HORA, agora)
        }
        if (falhas == 0) {
            editor.putLong(CHAVE_ULTIMO_SUCESSO, agora)
        }
        editor.apply()
        return Resultado(enviadas, puladas, falhas, ultimoErro, continua)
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
