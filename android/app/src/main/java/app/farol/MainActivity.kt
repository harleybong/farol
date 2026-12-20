package app.farol

import android.Manifest
import android.app.Activity
import android.content.Context
import android.content.pm.PackageManager
import android.app.PendingIntent
import android.content.Intent
import android.content.pm.PackageInstaller
import android.content.SharedPreferences
import android.content.res.ColorStateList
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.graphics.Color
import android.graphics.Outline
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.hardware.biometrics.BiometricManager
import android.hardware.biometrics.BiometricPrompt
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.CancellationSignal
import android.provider.OpenableColumns
import android.provider.Settings
import android.text.InputType
import android.util.Base64
import android.view.Gravity
import android.view.View
import android.view.ViewOutlineProvider
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.view.WindowManager
import android.widget.Button
import android.widget.FrameLayout
import android.widget.ImageView
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.ScrollView
import android.widget.Switch
import android.widget.TextView
import org.json.JSONArray
import org.json.JSONObject
import java.net.HttpURLConnection
import java.io.File
import java.net.URL
import java.util.Locale
import java.util.concurrent.Executors

/**
 * Interface Android do Farol, em Kotlin com vistas do sistema, sem
 * dependências de interface. O visual segue a prévia aprovada:
 * fundo claro suave, cartões brancos arredondados, destaque azul
 * esverdeado, medidores em grade, apps em cartões com ponto de
 * estado e interruptor, arquivos com ícone colorido e barra
 * inferior com destaque no item ativo. Toda a conversa com o
 * servidor passa pelo núcleo Rust.
 *
 * Endereços e usuário ficam em SharedPreferences. A senha, quando o
 * usuário pede para lembrar, fica cifrada com chave AES-GCM do
 * Android Keystore, que nunca sai do aparelho. Tema escuro e
 * desbloqueio por digital são opcionais e ficam guardados também.
 */
class MainActivity : Activity() {

    private val executor = Executors.newSingleThreadExecutor()
    private val executorIcones = Executors.newCachedThreadPool()
    private val cacheIcones = mutableMapOf<String, Bitmap>()
    private val iconesAguardando = mutableMapOf<String, MutableList<(Bitmap) -> Unit>>()
    private var sessionId: Long = 0
    private var conectado = false
    private var demo = false
    private var caminho = "/DATA"
    private var raizAtual = "/DATA"
    private var escolhendoPasta = false
    private var apps = JSONArray()
    private var telaAtual = "Conectar"
    private var energiaPendente: String? = null
    private var tentativaReconectar = 0

    // Marcador de renderização: cada abertura de tela ganha um
    // número novo e a resposta assíncrona só desenha se ainda
    // for a abertura vigente. Sem isso, abrir a mesma tela duas
    // vezes seguidas fazia as duas respostas acrescentarem o
    // conteúdo no mesmo contêiner, duplicando a tela.
    private var renderizacaoAtual = 0

    // Pilha do botão voltar: cada passo guarda a tela e a pasta
    // de onde a pessoa veio, para voltar dentro do app em vez
    // de fechar tudo.
    private data class Passo(
        val tela: String,
        val caminho: String,
        val raiz: String,
        val escolhendo: Boolean
    )
    private val pilhaVoltar = mutableListOf<Passo>()
    private var voltando = false

    private fun registrarPasso() {
        if (voltando || !conectado) return
        val passo = Passo(telaAtual, caminho, raizAtual, escolhendoPasta)
        if (pilhaVoltar.lastOrNull() != passo) pilhaVoltar.add(passo)
        if (pilhaVoltar.size > 40) pilhaVoltar.removeAt(0)
    }
    private var backupRodando = false
    // Atualização achada na checagem: versão e endereço do APK
    // na release. Vazio quando não há versão nova.
    private var atualizacaoVersao = ""
    private var atualizacaoUrl = ""
    private var baixandoAtualizacao = false

    private lateinit var prefs: SharedPreferences
    private lateinit var raiz: LinearLayout
    private lateinit var cabecalho: LinearLayout
    private lateinit var tituloCabecalho: TextView
    private lateinit var subtituloCabecalho: TextView
    private lateinit var conteudo: LinearLayout
    private lateinit var barra: LinearLayout
    private lateinit var aviso: TextView
    private lateinit var botaoTema: Button
    private lateinit var progresso: ProgressBar

    // Paleta da prévia.
    private val temaEscuro: Boolean
        get() = prefs.getBoolean(CHAVE_TEMA, false)
    private val corFundo: Int
        get() = if (temaEscuro) Color.rgb(12, 20, 27) else Color.rgb(238, 242, 245)
    private val corCartao: Int
        get() = if (temaEscuro) Color.rgb(22, 34, 44) else Color.WHITE
    private val corTexto: Int
        get() = if (temaEscuro) Color.rgb(238, 246, 250) else Color.rgb(20, 33, 43)
    private val corSuave: Int
        get() = if (temaEscuro) Color.rgb(163, 183, 197) else Color.rgb(95, 116, 130)
    private val corBorda: Int
        get() = if (temaEscuro) Color.rgb(42, 61, 75) else Color.rgb(219, 228, 234)
    private val corCampo: Int
        get() = if (temaEscuro) Color.rgb(28, 43, 55) else Color.rgb(244, 248, 250)
    private val corDestaque: Int = Color.rgb(11, 126, 164)
    private val corVerde: Int = Color.rgb(10, 160, 110)

    override fun attachBaseContext(base: Context) {
        // Idioma fixado nos Ajustes vale desde a abertura. No
        // modo sistema, o Android resolve pelos recursos.
        super.attachBaseContext(Idioma.aplicar(base))
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        prefs = getSharedPreferences("farol", Context.MODE_PRIVATE)
        configurarBordaABorda()
        caminho = prefs.getString(CHAVE_PASTA, "")?.ifEmpty { "/DATA" } ?: "/DATA"
        raizAtual = prefs.getString(CHAVE_RAIZ, "") ?: ""
        if (raizAtual.isEmpty() ||
            (caminho != raizAtual && !caminho.startsWith("$raizAtual/"))
        ) {
            // Sem pasta inicial guardada, ou guardada de outra
            // árvore: a inicial passa a ser o primeiro trecho do
            // caminho, para o voltar subir pasta por pasta.
            raizAtual = "/" + caminho.trim('/').substringBefore('/')
        }
        escolhendoPasta = prefs.getString(CHAVE_PASTA, "").isNullOrEmpty()
        sessionId = try {
            RustCore.nativeCreate()
        } catch (e: Throwable) {
            // Inclui falha de carga da biblioteca, que chega como
            // ExceptionInInitializerError e não como
            // UnsatisfiedLinkError. Sem núcleo o app abre e avisa,
            // em vez de fechar na abertura.
            android.util.Log.e("Farol", "Núcleo Rust não carregou", e)
            0
        }

        raiz = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
        // Respiro das barras do sistema e do recorte da câmera: o
        // fundo cobre a tela toda, mas o conteúdo fica abaixo do
        // relógio e acima da barra de navegação.
        raiz.setOnApplyWindowInsetsListener { vista, insets ->
            try {
                aplicarInsets(vista, insets)
            } catch (e: Throwable) {
                android.util.Log.e("Farol", "Insets falharam", e)
                insets
            }
        }
        cabecalho = montarCabecalho()
        aviso = TextView(this).apply {
            textSize = 13f
            setPadding(dp(14), dp(10), dp(14), dp(10))
            visibility = View.GONE
            layoutParams = LinearLayout.LayoutParams(-1, -2).apply {
                setMargins(dp(16), dp(4), dp(16), dp(8))
            }
        }
        progresso = ProgressBar(this, null, android.R.attr.progressBarStyleHorizontal).apply {
            visibility = View.GONE
            isIndeterminate = true
            progressTintList = ColorStateList.valueOf(corDestaque)
            layoutParams = LinearLayout.LayoutParams(-1, dp(4)).apply {
                setMargins(dp(16), 0, dp(16), dp(6))
            }
        }
        val rolagem = ScrollView(this)
        conteudo = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            // Espaço no fim para a barra flutuante não cobrir nada.
            setPadding(dp(16), dp(8), dp(16), dp(108))
        }
        rolagem.addView(conteudo)
        barra = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            visibility = View.GONE
            setPadding(dp(6), dp(6), dp(6), dp(6))
            elevation = dp(10).toFloat()
            layoutParams = FrameLayout.LayoutParams(-1, -2, Gravity.BOTTOM).apply {
                setMargins(dp(16), 0, dp(16), dp(14))
            }
        }
        val palco = FrameLayout(this)
        palco.addView(rolagem, FrameLayout.LayoutParams(-1, -1))
        palco.addView(barra)
        raiz.addView(cabecalho)
        raiz.addView(aviso)
        raiz.addView(progresso)
        raiz.addView(palco, LinearLayout.LayoutParams(-1, 0, 1f))
        setContentView(raiz)
        aplicarTema()
        if (sessionId == 0L) {
            mostrarAviso(getString(R.string.nucleo_nao_carregou_reinstale))
        }

        if (prefs.getBoolean(CHAVE_DIGITAL, false) && digitalDisponivel()) {
            telaBloqueado()
            pedirDigital()
        } else {
            tentarReconectar()
        }
    }

    // Pasta mãe de um caminho, sem barra no fim. Devolve o
    // próprio caminho quando já está na raiz do servidor.
    private fun pastaMae(caminhoAtual: String): String {
        val limpo = caminhoAtual.trimEnd('/')
        if (limpo.isEmpty() || limpo == "/") return "/"
        val mae = limpo.substringBeforeLast('/', "")
        return mae.ifEmpty { "/" }
    }

    @Deprecated("Pilha própria do Farol")
    override fun onBackPressed() {
        // Ordem do voltar nos Arquivos: primeiro sobe uma pasta
        // por vez até a pasta inicial, depois volta para o
        // seletor de pastas, e só então usa a pilha de telas.
        // Antes, quando a pasta inicial guardada vinha igual à
        // pasta atual, por exemplo ao reabrir o app já dentro de
        // uma subpasta, o voltar caía direto na pilha e ia para
        // outra aba.
        if (conectado && telaAtual == "Arquivos" && !escolhendoPasta) {
            val atual = caminho.trimEnd('/').ifEmpty { "/" }
            val inicial = raizAtual.trimEnd('/').ifEmpty { "/" }
            if (atual != inicial && atual.startsWith("$inicial/")) {
                caminho = pastaMae(atual)
                guardarPasta()
                telaArquivos()
                return
            }
            if (atual != inicial) {
                // Pasta inicial guardada não é mãe da atual: sobe
                // pela pasta mãe mesmo assim, até a raiz.
                val mae = pastaMae(atual)
                if (mae != atual) {
                    caminho = mae
                    if (!caminho.startsWith("$inicial/") && caminho != inicial) {
                        raizAtual = caminho
                    }
                    guardarPasta()
                    telaArquivos()
                    return
                }
            }
            // Na pasta inicial, voltar abre o seletor de pastas.
            escolhendoPasta = true
            telaPastas()
            return
        }
        val passo = pilhaVoltar.removeLastOrNull()
        if (passo == null) {
            super.onBackPressed()
            return
        }
        voltando = true
        caminho = passo.caminho
        raizAtual = passo.raiz
        escolhendoPasta = passo.escolhendo
        guardarPasta()
        when (passo.tela) {
            "Painel" -> telaPainel()
            "Apps" -> telaApps()
            "Arquivos" -> telaArquivos()
            "Atalhos" -> telaAtalhos()
            "Ajustes" -> telaAjustes()
            else -> telaConectar()
        }
        voltando = false
    }

    override fun onDestroy() {
        if (sessionId != 0L) RustCore.nativeDestroy(sessionId)
        executor.shutdown()
        executorIcones.shutdown()
        super.onDestroy()
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode != PEDIDO_ARQUIVO || resultCode != RESULT_OK) return
        val uri = data?.data ?: return
        enviarArquivo(uri)
    }

    override fun onRequestPermissionsResult(
        requestCode: Int, permissions: Array<out String>, grantResults: IntArray
    ) {
        super.onRequestPermissionsResult(requestCode, permissions, grantResults)
        if (requestCode != PEDIDO_FOTOS && requestCode != PEDIDO_FOTOS_AUTO) return
        if (grantResults.firstOrNull() == PackageManager.PERMISSION_GRANTED) {
            if (requestCode == PEDIDO_FOTOS_AUTO) {
                ligarBackupAutomatico()
            } else {
                rodarBackupFotos()
            }
        } else {
            if (requestCode == PEDIDO_FOTOS_AUTO) {
                prefs.edit().putBoolean(BackupAutomatico.CHAVE_ATIVO, false).apply()
                telaAjustes()
            }
            mostrarAviso(getString(R.string.sem_permissao_fotos))
        }
    }

    private fun dp(v: Int): Int = (v * resources.displayMetrics.density).toInt()

    // Peças visuais da prévia.

    private fun fundoArredondado(cor: Int, raio: Int, borda: Int? = null): GradientDrawable =
        GradientDrawable().apply {
            shape = GradientDrawable.RECTANGLE
            cornerRadius = dp(raio).toFloat()
            setColor(cor)
            if (borda != null) setStroke(dp(1), borda)
        }

    // Desenho de borda a borda: sem pedir isso, o Android pinta a
    // faixa da barra de status de preto a partir do notch. Aqui as
    // barras ficam transparentes sobre o fundo do app e só os
    // ícones mudam conforme o tema, escuros no claro e claros no
    // escuro, para continuarem legíveis.
    private fun aplicarInsets(vista: View, insets: WindowInsets): WindowInsets {
            val topo: Int
            val baixo: Int
            val esquerda: Int
            val direita: Int
            if (Build.VERSION.SDK_INT >= 30) {
                val barras = insets.getInsets(
                    WindowInsets.Type.systemBars() or WindowInsets.Type.displayCutout()
                )
                topo = barras.top
                baixo = barras.bottom
                esquerda = barras.left
                direita = barras.right
            } else {
                @Suppress("DEPRECATION")
                topo = insets.systemWindowInsetTop
                @Suppress("DEPRECATION")
                baixo = insets.systemWindowInsetBottom
                @Suppress("DEPRECATION")
                esquerda = insets.systemWindowInsetLeft
                @Suppress("DEPRECATION")
                direita = insets.systemWindowInsetRight
            }
            vista.setPadding(esquerda, topo, direita, baixo)
            return insets
    }

    private fun configurarBordaABorda() {
        try {
            configurarBordaABordaInterno()
        } catch (e: Throwable) {
            android.util.Log.e("Farol", "Borda a borda falhou", e)
        }
    }

    private fun configurarBordaABordaInterno() {
        window.statusBarColor = Color.TRANSPARENT
        window.navigationBarColor = Color.TRANSPARENT
        if (Build.VERSION.SDK_INT >= 29) {
            window.isStatusBarContrastEnforced = false
            window.isNavigationBarContrastEnforced = false
        }
        if (Build.VERSION.SDK_INT >= 28) {
            window.attributes.layoutInDisplayCutoutMode =
                WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES
        }
        if (Build.VERSION.SDK_INT >= 30) {
            window.setDecorFitsSystemWindows(false)
        } else {
            @Suppress("DEPRECATION")
            window.decorView.systemUiVisibility =
                View.SYSTEM_UI_FLAG_LAYOUT_STABLE or
                    View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN or
                    View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
        }
        atualizarBarrasSistema()
    }

    private fun atualizarBarrasSistema() {
        try {
            atualizarBarrasSistemaInterno()
        } catch (e: Throwable) {
            android.util.Log.e("Farol", "Barras do sistema falharam", e)
        }
    }

    private fun atualizarBarrasSistemaInterno() {
        val iconesEscuros = !temaEscuro
        if (Build.VERSION.SDK_INT >= 30) {
            val aparencia = if (iconesEscuros) {
                WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS or
                    WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
            } else {
                0
            }
            window.insetsController?.setSystemBarsAppearance(
                aparencia,
                WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS or
                    WindowInsetsController.APPEARANCE_LIGHT_NAVIGATION_BARS
            )
        } else {
            @Suppress("DEPRECATION")
            var flags = window.decorView.systemUiVisibility
            @Suppress("DEPRECATION")
            flags = if (iconesEscuros) {
                flags or View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR or
                    View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR
            } else {
                flags and View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR.inv() and
                    View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR.inv()
            }
            @Suppress("DEPRECATION")
            window.decorView.systemUiVisibility = flags
        }
    }

    private fun montarCabecalho(): LinearLayout {
        val linha = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(18), dp(16), dp(18), dp(8))
        }
        // Logo do Farol, o mesmo ícone do lançador, no lugar da
        // letra genérica de antes.
        linha.addView(ImageView(this).apply {
            val icone = resources.getIdentifier(
                "ic_launcher", "mipmap", packageName
            )
            if (icone != 0) setImageResource(icone)
            scaleType = ImageView.ScaleType.CENTER_CROP
            contentDescription = getString(R.string.app_name)
            outlineProvider = object : ViewOutlineProvider() {
                override fun getOutline(view: View, outline: Outline) {
                    outline.setRoundRect(
                        0, 0, view.width, view.height, dp(11).toFloat()
                    )
                }
            }
            clipToOutline = true
            layoutParams = LinearLayout.LayoutParams(dp(38), dp(38))
        })
        val textos = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(11), 0, dp(8), 0)
            layoutParams = LinearLayout.LayoutParams(0, -2, 1f)
        }
        tituloCabecalho = TextView(this).apply {
            text = getString(R.string.app_name)
            textSize = 19f
            typeface = Typeface.DEFAULT_BOLD
        }
        subtituloCabecalho = TextView(this).apply {
            text = getString(R.string.cabecalho_subtitulo)
            textSize = 12f
        }
        textos.addView(tituloCabecalho)
        textos.addView(subtituloCabecalho)
        linha.addView(textos)
        botaoTema = botaoPequeno(getString(R.string.tema)) {
            prefs.edit().putBoolean(CHAVE_TEMA, !temaEscuro).apply()
            aplicarTema()
            abrir(telaAtual)
        }
        linha.addView(botaoTema)
        return linha
    }

    private fun atualizarCabecalho(titulo: String, subtitulo: String) {
        tituloCabecalho.text = titulo
        subtituloCabecalho.text = subtitulo
        tituloCabecalho.setTextColor(corTexto)
        subtituloCabecalho.setTextColor(corSuave)
    }

    private fun aplicarTema() {
        raiz.setBackgroundColor(corFundo)
        atualizarBarrasSistema()
        aviso.setTextColor(corTexto)
        aviso.background = fundoArredondado(
            if (temaEscuro) Color.rgb(38, 52, 40) else Color.rgb(231, 246, 238),
            14,
            if (temaEscuro) Color.rgb(58, 92, 70) else Color.rgb(178, 226, 200)
        )
        barra.background = fundoArredondado(corCartao, 26, corBorda)
        atualizarBarra()
    }

    private fun atualizarBarra() {
        barra.removeAllViews()
        listOf("Painel", "Apps", "Arquivos", "Atalhos", "Ajustes").forEach { rotulo ->
            val ativo = rotulo == telaAtual
            barra.addView(Button(this).apply {
                text = rotuloTela(rotulo)
                textSize = 11f
                isAllCaps = false
                typeface = Typeface.DEFAULT_BOLD
                setTextColor(if (ativo) corDestaque else corSuave)
                background = if (ativo) {
                    fundoArredondado(
                        if (temaEscuro) Color.rgb(18, 48, 62) else Color.rgb(224, 240, 247), 999
                    )
                } else {
                    fundoArredondado(Color.TRANSPARENT, 999)
                }
                stateListAnimator = null
                layoutParams = LinearLayout.LayoutParams(0, dp(44), 1f).apply {
                    setMargins(dp(2), 0, dp(2), 0)
                }
                setOnClickListener { abrir(rotulo) }
            })
        }
    }

    // Nome visível de cada tela. O identificador interno continua
    // o mesmo em qualquer idioma, para a pilha do voltar e a
    // navegação não dependerem do texto mostrado.
    private fun rotuloTela(tela: String): String = getString(
        when (tela) {
            "Painel" -> R.string.nav_painel
            "Apps" -> R.string.nav_apps
            "Arquivos" -> R.string.nav_arquivos
            "Atalhos" -> R.string.nav_atalhos
            "Ajustes" -> R.string.nav_ajustes
            else -> R.string.conectar
        }
    )

    private fun localeAtual(): Locale =
        resources.configuration.locales[0] ?: Locale.getDefault()

    // Troca o idioma na hora, sem recriar a atividade: sessão,
    // pilha do voltar, pasta aberta e backup continuam intactos.
    private fun aplicarIdioma(escolha: String) {
        prefs.edit().putString(Idioma.CHAVE, escolha).apply()
        Idioma.aplicarNaTela(this)
        botaoTema.text = getString(R.string.tema)
        telaAjustes()
        mostrarAviso(getString(R.string.idioma_aplicado))
    }

    private fun cartao(): LinearLayout {
        val cartao = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = fundoArredondado(corCartao, 18, corBorda)
            elevation = dp(1).toFloat()
            setPadding(dp(14), dp(14), dp(14), dp(14))
            layoutParams = LinearLayout.LayoutParams(-1, -2).apply {
                setMargins(0, 0, 0, dp(12))
            }
        }
        conteudo.addView(cartao)
        return cartao
    }

    private fun rotulo(texto: String, pai: LinearLayout = conteudo): TextView {
        val vista = TextView(this).apply {
            text = texto
            textSize = 14f
            setTextColor(corTexto)
            setPadding(0, dp(3), 0, dp(3))
        }
        pai.addView(vista)
        return vista
    }

    private fun rotuloSuave(texto: String, pai: LinearLayout = conteudo): TextView {
        val vista = TextView(this).apply {
            text = texto
            textSize = 12.5f
            setTextColor(corSuave)
            setLineSpacing(0f, 1.25f)
            setPadding(0, dp(2), 0, dp(2))
        }
        pai.addView(vista)
        return vista
    }

    private fun rotuloForte(texto: String, pai: LinearLayout = conteudo): TextView {
        val vista = TextView(this).apply {
            text = texto
            textSize = 15f
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(corTexto)
            setPadding(0, dp(2), 0, dp(2))
        }
        pai.addView(vista)
        return vista
    }

    private fun selo(texto: String) {
        conteudo.addView(TextView(this).apply {
            text = texto
            textSize = 11f
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(Color.rgb(180, 83, 9))
            background = fundoArredondado(Color.TRANSPARENT, 99, Color.rgb(217, 119, 6))
            setPadding(dp(10), dp(4), dp(10), dp(4))
            layoutParams = LinearLayout.LayoutParams(-2, -2).apply {
                setMargins(0, dp(2), 0, dp(11))
            }
        })
    }

    /**
     * Campo com fundo suave, borda clara e altura normal, bem
     * visível no tema claro e no escuro. Rótulo curto logo acima.
     */
    private fun campo(
        rotulo: String,
        pai: LinearLayout,
        senha: Boolean = false,
        dica: String = ""
    ): EditText {
        pai.addView(TextView(this).apply {
            text = rotulo
            textSize = 12f
            setTextColor(corSuave)
            setPadding(dp(2), dp(7), 0, dp(5))
        })
        val campo = EditText(this).apply {
            textSize = 15f
            setTextColor(corTexto)
            setHintTextColor(corSuave)
            hint = dica
            background = fundoArredondado(corCampo, 13, corBorda)
            setPadding(dp(12), dp(12), dp(12), dp(12))
            isSingleLine = true
            if (senha) inputType = InputType.TYPE_CLASS_TEXT or
                InputType.TYPE_TEXT_VARIATION_PASSWORD
            layoutParams = LinearLayout.LayoutParams(-1, -2).apply {
                setMargins(0, 0, 0, dp(6))
            }
        }
        pai.addView(campo)
        return campo
    }

    private fun botaoPrincipal(
        rotulo: String,
        pai: LinearLayout = conteudo,
        acao: () -> Unit
    ): Button {
        val botao = Button(this).apply {
            text = rotulo
            textSize = 15f
            isAllCaps = false
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(Color.WHITE)
            background = fundoArredondado(corDestaque, 15)
            stateListAnimator = null
            setPadding(dp(10), dp(14), dp(10), dp(14))
            layoutParams = LinearLayout.LayoutParams(-1, -2).apply {
                setMargins(0, dp(9), 0, dp(2))
            }
            setOnClickListener { acao() }
        }
        pai.addView(botao)
        return botao
    }

    private fun botaoSecundario(
        rotulo: String,
        pai: LinearLayout = conteudo,
        acao: () -> Unit
    ): Button {
        val botao = Button(this).apply {
            text = rotulo
            textSize = 14.5f
            isAllCaps = false
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(corTexto)
            background = fundoArredondado(Color.TRANSPARENT, 13, corBorda)
            stateListAnimator = null
            setPadding(dp(10), dp(10), dp(10), dp(10))
            layoutParams = LinearLayout.LayoutParams(-1, -2).apply {
                setMargins(0, dp(9), 0, dp(2))
            }
            setOnClickListener { acao() }
        }
        pai.addView(botao)
        return botao
    }

    private fun botaoPequeno(rotulo: String, acao: () -> Unit): Button =
        Button(this).apply {
            text = rotulo
            textSize = 12f
            isAllCaps = false
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(corTexto)
            background = fundoArredondado(Color.TRANSPARENT, 12, corBorda)
            stateListAnimator = null
            setPadding(dp(9), dp(7), dp(9), dp(7))
            layoutParams = LinearLayout.LayoutParams(-2, -2)
            setOnClickListener { acao() }
        }

    private fun linha(pai: LinearLayout, divisor: Boolean = true): LinearLayout {
        val linha = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(0, dp(11), 0, dp(11))
        }
        pai.addView(linha)
        if (divisor) {
            pai.addView(View(this).apply {
                setBackgroundColor(corBorda)
                layoutParams = LinearLayout.LayoutParams(-1, dp(1))
            })
        }
        return linha
    }

    private fun iconeColorido(letra: String, cor: Int): TextView =
        TextView(this).apply {
            text = letra
            textSize = 15f
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(Color.WHITE)
            gravity = Gravity.CENTER
            background = fundoArredondado(cor, 13)
            layoutParams = LinearLayout.LayoutParams(dp(42), dp(42)).apply {
                setMargins(0, 0, dp(11), 0)
            }
        }


    /**
     * Ícone real do app, baixado em segundo plano e guardado em
     * memória. Enquanto baixa, e se não houver ícone ou a busca
     * falhar, fica a letra colorida da prévia.
     */
    private fun iconeApp(app: JSONObject?, letra: String, cor: Int): FrameLayout {
        val caixa = FrameLayout(this).apply {
            background = fundoArredondado(cor, 13)
            clipToOutline = true
            outlineProvider = object : android.view.ViewOutlineProvider() {
                override fun getOutline(view: View, outline: Outline) {
                    outline.setRoundRect(0, 0, view.width, view.height, dp(13).toFloat())
                }
            }
            layoutParams = LinearLayout.LayoutParams(dp(42), dp(42)).apply {
                setMargins(0, 0, dp(11), 0)
            }
        }
        val letraView = TextView(this).apply {
            text = letra
            textSize = 15f
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(Color.WHITE)
            gravity = Gravity.CENTER
            layoutParams = FrameLayout.LayoutParams(-1, -1)
        }
        caixa.addView(letraView)
        val urlBruta = app?.optString("icon_url")?.trim().orEmpty()
        if (urlBruta.isEmpty() || urlBruta == "null") return caixa
        val url = if (urlBruta.startsWith("http://") || urlBruta.startsWith("https://")) {
            urlBruta
        } else {
            val web = app?.optString("web_url").orEmpty()
            val origem = try {
                val uri = Uri.parse(web)
                if (uri.scheme != null && uri.host != null) {
                    "${uri.scheme}://${uri.host}" +
                        if (uri.port > 0) ":${uri.port}" else ""
                } else {
                    ""
                }
            } catch (e: Exception) {
                ""
            }
            if (origem.isEmpty()) return caixa
            origem + if (urlBruta.startsWith("/")) urlBruta else "/$urlBruta"
        }
        val imagem = ImageView(this).apply {
            scaleType = ImageView.ScaleType.CENTER_CROP
            visibility = View.GONE
            layoutParams = FrameLayout.LayoutParams(-1, -1)
        }
        caixa.addView(imagem)
        fun mostrar(bitmap: Bitmap) {
            imagem.setImageBitmap(bitmap)
            imagem.visibility = View.VISIBLE
            letraView.visibility = View.GONE
            caixa.background = fundoArredondado(corCampo, 13)
        }
        cacheIcones[url]?.let {
            mostrar(it)
            return caixa
        }
        val aguardando = iconesAguardando[url]
        if (aguardando != null) {
            aguardando.add { mostrar(it) }
            return caixa
        }
        iconesAguardando[url] = mutableListOf({ mostrar(it) })
        executorIcones.execute {
            var bitmap: Bitmap? = null
            try {
                val conexao = URL(url).openConnection() as HttpURLConnection
                conexao.connectTimeout = 5000
                conexao.readTimeout = 5000
                conexao.instanceFollowRedirects = true
                conexao.inputStream.use { entrada ->
                    bitmap = BitmapFactory.decodeStream(entrada)
                }
            } catch (e: Exception) {
                bitmap = null
            }
            val baixado = bitmap
            runOnUiThread {
                val esperando = iconesAguardando.remove(url).orEmpty()
                if (baixado != null) {
                    cacheIcones[url] = baixado
                    esperando.forEach { it(baixado) }
                }
            }
        }
        return caixa
    }

    private fun pontoEstado(ligado: Boolean): View = View(this).apply {
        background = GradientDrawable().apply {
            shape = GradientDrawable.OVAL
            setColor(if (ligado) corVerde else Color.rgb(220, 38, 38))
        }
        layoutParams = LinearLayout.LayoutParams(dp(9), dp(9)).apply {
            setMargins(dp(4), 0, dp(10), 0)
        }
    }

    private fun textosDaLinha(
        pai: LinearLayout,
        titulo: String,
        subtitulo: String
    ) {
        val textos = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            layoutParams = LinearLayout.LayoutParams(0, -2, 1f)
        }
        textos.addView(TextView(this).apply {
            text = titulo
            textSize = 15f
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(corTexto)
        })
        if (subtitulo.isNotEmpty()) {
            textos.addView(TextView(this).apply {
                text = subtitulo
                textSize = 12.5f
                setTextColor(corSuave)
                setPadding(0, dp(2), 0, 0)
            })
        }
        pai.addView(textos)
    }

    private fun interruptor(
        ligado: Boolean,
        aoMudar: (Boolean) -> Unit
    ): Switch = Switch(this).apply {
        isChecked = ligado
        showText = false
        thumbTintList = ColorStateList(
            arrayOf(intArrayOf(android.R.attr.state_checked), intArrayOf()),
            intArrayOf(Color.WHITE, Color.WHITE)
        )
        trackTintList = ColorStateList(
            arrayOf(intArrayOf(android.R.attr.state_checked), intArrayOf()),
            intArrayOf(corVerde, if (temaEscuro) Color.rgb(58, 76, 90) else Color.rgb(203, 216, 226))
        )
        setOnCheckedChangeListener { _, marcado -> aoMudar(marcado) }
    }

    private fun mostrarAviso(mensagem: String) {
        aviso.text = mensagem
        aviso.visibility = if (mensagem.isEmpty()) View.GONE else View.VISIBLE
    }

    /** Roda um comando no núcleo fora da tela e entrega o JSON. */
    private fun comando(
        cmd: JSONObject,
        aoFalhar: ((String) -> Unit)? = null,
        aoResponder: (JSONObject) -> Unit
    ) {
        if (sessionId == 0L) {
            val mensagem = getString(R.string.nucleo_nao_carregou)
            if (aoFalhar != null) aoFalhar(mensagem) else mostrarAviso(mensagem)
            return
        }
        progresso.visibility = View.VISIBLE
        mostrarAviso("")
        executor.execute {
            val raw = try {
                RustCore.nativeCommand(sessionId, cmd.toString())
            } catch (e: Throwable) {
                android.util.Log.e("Farol", "Comando do núcleo falhou", e)
                runOnUiThread {
                    progresso.visibility = View.GONE
                    val mensagem = getString(R.string.nucleo_falhou_responder)
                    if (aoFalhar != null) aoFalhar(mensagem) else mostrarAviso(mensagem)
                }
                return@execute
            }
            val resp = try {
                JSONObject(raw ?: "{}")
            } catch (e: Exception) {
                JSONObject().put("ok", false)
                        .put("error", getString(R.string.resposta_ilegivel_nucleo))
            }
            runOnUiThread {
                progresso.visibility = View.GONE
                try {
                    if (resp.optBoolean("ok")) {
                        aoResponder(resp.optJSONObject("data") ?: JSONObject())
                    } else {
                        val mensagem = TextosNucleo.traduzir(
                            this,
                            resp.optString("error", getString(R.string.algo_deu_errado))
                        )
                        if (aoFalhar != null) aoFalhar(mensagem) else mostrarAviso(mensagem)
                    }
                } catch (e: Throwable) {
                    android.util.Log.e("Farol", "Desenho da resposta falhou", e)
                    mostrarAviso(getString(R.string.algo_deu_errado_mostrar))
                }
            }
        }
    }

    /**
     * Comando síncrono no núcleo, para uso dentro do executor em
     * tarefas longas como o backup de fotos. Devolve o objeto data
     * ou lança exceção com a mensagem de erro do núcleo.
     */
    private fun comandoSync(cmd: JSONObject): JSONObject {
        val raw = RustCore.nativeCommand(sessionId, cmd.toString())
        val resp = try {
            JSONObject(raw ?: "{}")
        } catch (e: Exception) {
            throw IllegalStateException(getString(R.string.resposta_ilegivel_nucleo))
        }
        if (!resp.optBoolean("ok")) {
            throw IllegalStateException(
                TextosNucleo.traduzir(
                    this,
                    resp.optString("error", getString(R.string.algo_deu_errado))
                )
            )
        }
        return resp.optJSONObject("data") ?: JSONObject()
    }

    private fun abrir(rotulo: String) {
        if (conectado && rotulo != telaAtual) registrarPasso()
        when (rotulo) {
            "Painel" -> telaPainel()
            "Apps" -> telaApps()
            "Arquivos" -> telaArquivos()
            "Atalhos" -> telaAtalhos()
            "Ajustes" -> telaAjustes()
            else -> telaConectar()
        }
    }

    private fun entrou(exemplo: Boolean) {
        if (!exemplo) {
            prefs.edit().putBoolean(CHAVE_SAIU, false).apply()
        }
        conectado = true
        demo = exemplo
        barra.visibility = View.VISIBLE
        telaPainel()
    }

    // Senha guardada: mora no CofreSenha, compartilhado com o
    // backup automático em segundo plano.

    private fun guardarSenha(senha: String) {
        if (!CofreSenha.guardar(prefs, senha)) {
            mostrarAviso(getString(R.string.nao_deu_guardar_senha))
        }
    }

    private fun senhaGuardada(): String = CofreSenha.ler(prefs)

    private fun apagarSenhaGuardada() {
        CofreSenha.apagar(prefs)
    }

    // Desbloqueio por digital com o BiometricPrompt da plataforma.

    private fun digitalDisponivel(): Boolean {
        if (Build.VERSION.SDK_INT < 28) return false
        val gerente = getSystemService(BiometricManager::class.java) ?: return false
        return gerente.canAuthenticate() == BiometricManager.BIOMETRIC_SUCCESS
    }

    private fun telaBloqueado() {
        renderizacaoAtual += 1
        telaAtual = "Bloqueado"
        atualizarCabecalho(
            getString(R.string.app_name),
            getString(R.string.desbloqueio_digital)
        )
        conteudo.removeAllViews()
        val cartao = cartao()
        rotuloForte(getString(R.string.confirme_digital), cartao)
        rotuloSuave(getString(R.string.use_digital_abrir), cartao)
        botaoPrincipal(getString(R.string.usar_digital), cartao) { pedirDigital() }
    }

    private fun pedirDigital() {
        if (Build.VERSION.SDK_INT < 28) {
            tentarReconectar()
            return
        }
        val prompt = BiometricPrompt.Builder(this)
            .setTitle(getString(R.string.desbloquear_farol))
            .setSubtitle(getString(R.string.use_digital_continuar))
            .setNegativeButton(getString(R.string.cancelar), mainExecutor) { _, _ ->
                mostrarAviso(getString(R.string.desbloqueio_cancelado))
            }
            .build()
        try {
            prompt.authenticate(
            CancellationSignal(), mainExecutor,
            object : BiometricPrompt.AuthenticationCallback() {
                override fun onAuthenticationSucceeded(
                    result: BiometricPrompt.AuthenticationResult?
                ) {
                    mostrarAviso("")
                    if (conectado) abrir(telaAtual) else tentarReconectar()
                }

                override fun onAuthenticationError(codigo: Int, mensagem: CharSequence?) {
                    mostrarAviso(getString(R.string.nao_deu_desbloquear, mensagem))
                }

                override fun onAuthenticationFailed() {
                    mostrarAviso(getString(R.string.digital_nao_reconhecida))
                }
            }
            )
        } catch (e: Throwable) {
            android.util.Log.e("Farol", "Digital falhou ao abrir", e)
            mostrarAviso(getString(R.string.nao_deu_abrir_digital))
        }
    }

    /**
     * Reconecta sozinho no último servidor conectado, se o
     * interruptor dos Ajustes estiver ligado, a pessoa não tiver
     * saído da conta e houver endereço, usuário e senha guardada.
     * O núcleo tenta a rede local primeiro e cai para o Tailscale.
     * Sem dados guardados, abre a tela de conectar em silêncio.
     * Se a tentativa falhar, cai para a tela de conectar com aviso.
     */
    private fun tentarReconectar() {
        val local = prefs.getString(CHAVE_LOCAL, "") ?: ""
        val tailscale = prefs.getString(CHAVE_TAILSCALE, "") ?: ""
        val usuario = prefs.getString(CHAVE_USUARIO, "") ?: ""
        val senha = senhaGuardada()
        val podeReconectar = prefs.getBoolean(CHAVE_RECONECTAR, true) &&
            !prefs.getBoolean(CHAVE_SAIU, false) &&
            (local.isNotBlank() || tailscale.isNotBlank()) &&
            usuario.isNotBlank() && senha.isNotEmpty()
        if (!podeReconectar) {
            telaConectar()
            return
        }
        val tentativa = ++tentativaReconectar
        renderizacaoAtual += 1
        telaAtual = "Conectando"
        atualizarCabecalho(
            getString(R.string.conectar),
            getString(R.string.reconectando_ultimo)
        )
        atualizarBarra()
        conteudo.removeAllViews()
        val cartao = cartao()
        rotuloForte(getString(R.string.conectando), cartao)
        rotuloSuave(getString(R.string.tentando_rede_local_tailscale), cartao)
        botaoSecundario(getString(R.string.conectar_manualmente), cartao) {
            tentativaReconectar++
            telaConectar()
        }
        val cmd = JSONObject()
            .put("cmd", "login")
            .put("local_addr", local)
            .put("tailscale_addr", tailscale)
            .put("username", usuario)
            .put("password", senha)
        comando(
            cmd,
            aoFalhar = { mensagem ->
                if (tentativa == tentativaReconectar) {
                    telaConectar()
                    mostrarAviso(getString(R.string.nao_deu_reconectar, mensagem))
                }
            }
        ) {
            if (tentativa == tentativaReconectar) entrou(exemplo = false)
        }
    }

    private fun telaConectar() {
        renderizacaoAtual += 1
        telaAtual = "Conectar"
        atualizarCabecalho(
            getString(R.string.conectar),
            getString(R.string.cabecalho_subtitulo)
        )
        atualizarBarra()
        conteudo.removeAllViews()
        val cartao = cartao()
        rotuloForte(getString(R.string.como_quer_conectar), cartao)
        rotuloSuave(getString(R.string.conectar_explicacao), cartao)
        var enderecoLocal = prefs.getString(CHAVE_LOCAL, "") ?: ""
        var enderecoTailscale = prefs.getString(CHAVE_TAILSCALE, "") ?: ""
        var mostrandoLocal = true
        val seg = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            background = fundoArredondado(
                if (temaEscuro) Color.rgb(28, 43, 55) else Color.rgb(226, 234, 240), 14
            )
            setPadding(dp(4), dp(4), dp(4), dp(4))
            layoutParams = LinearLayout.LayoutParams(-1, -2).apply {
                setMargins(0, dp(10), 0, dp(4))
            }
        }
        lateinit var endereco: EditText
        lateinit var botaoLocal: Button
        lateinit var botaoTailscale: Button
        fun pintarSeg() {
            listOf(botaoLocal to mostrandoLocal, botaoTailscale to !mostrandoLocal)
                .forEach { (botao, ativo) ->
                    botao.background = fundoArredondado(
                        if (ativo) corCartao else Color.TRANSPARENT, 10
                    )
                    botao.setTextColor(if (ativo) corTexto else corSuave)
                }
        }
        fun botaoSeg(rotulo: String, local: Boolean): Button = Button(this).apply {
            text = rotulo
            textSize = 13.5f
            isAllCaps = false
            typeface = Typeface.DEFAULT_BOLD
            stateListAnimator = null
            setPadding(dp(6), dp(9), dp(6), dp(9))
            layoutParams = LinearLayout.LayoutParams(0, -2, 1f)
            setOnClickListener {
                if (mostrandoLocal == local) return@setOnClickListener
                if (mostrandoLocal) {
                    enderecoLocal = endereco.text.toString()
                } else {
                    enderecoTailscale = endereco.text.toString()
                }
                mostrandoLocal = local
                endereco.setText(if (local) enderecoLocal else enderecoTailscale)
                endereco.hint = if (local) "192.168.1.10" else getString(R.string.dica_tailscale)
                pintarSeg()
            }
        }
        botaoLocal = botaoSeg(getString(R.string.rede_local), true)
        botaoTailscale = botaoSeg("Tailscale", false)
        seg.addView(botaoLocal)
        seg.addView(botaoTailscale)
        cartao.addView(seg)
        endereco = campo(getString(R.string.endereco_servidor), cartao, dica = "192.168.1.10")
        endereco.setText(enderecoLocal)
        pintarSeg()
        fun guardarEnderecos() {
            if (mostrandoLocal) {
                enderecoLocal = endereco.text.toString()
            } else {
                enderecoTailscale = endereco.text.toString()
            }
        }
        val usuario = campo(getString(R.string.usuario), cartao)
        usuario.setText(prefs.getString(CHAVE_USUARIO, ""))
        val senha = campo(getString(R.string.senha), cartao, senha = true)
        val lembrar = prefs.getBoolean(CHAVE_LEMBRAR, false)
        if (lembrar) senha.setText(senhaGuardada())
        var lembrarSenha = lembrar
        val linhaLembrar = linha(cartao, divisor = false)
        textosDaLinha(
            linhaLembrar,
            getString(R.string.lembrar_senha),
            getString(R.string.lembrar_senha_detalhe)
        )
        linhaLembrar.addView(interruptor(lembrar) { marcado ->
            lembrarSenha = marcado
            if (!marcado) apagarSenhaGuardada()
        })
        botaoPrincipal(getString(R.string.entrar), cartao) {
            val senhaDigitada = senha.text.toString()
            guardarEnderecos()
            prefs.edit()
                .putString(CHAVE_LOCAL, enderecoLocal)
                .putString(CHAVE_TAILSCALE, enderecoTailscale)
                .putString(CHAVE_USUARIO, usuario.text.toString())
                .putBoolean(CHAVE_LEMBRAR, lembrarSenha)
                .apply()
            if (lembrarSenha) guardarSenha(senhaDigitada) else apagarSenhaGuardada()
            val cmd = JSONObject()
                .put("cmd", "login")
                .put("local_addr", enderecoLocal)
                .put("tailscale_addr", enderecoTailscale)
                .put("username", usuario.text.toString())
                .put("password", senhaDigitada)
            if (!lembrarSenha) senha.text.clear()
            comando(cmd) { entrou(exemplo = false) }
        }
        botaoSecundario(getString(R.string.procurar_rede_local), cartao) {
            guardarEnderecos()
            val dica = enderecoLocal.trim().ifEmpty { "192.168.1.1" }
            comando(
                JSONObject().put("cmd", "discover").put("hint", dica)
            ) { dados ->
                val achados = dados.optJSONArray("items") ?: JSONArray()
                if (achados.length() > 0) {
                    val achado = achados.optString(0)
                    enderecoLocal = achado
                    if (mostrandoLocal) endereco.setText(achado)
                    mostrarAviso(getString(R.string.servidor_encontrado, achado))
                } else {
                    mostrarAviso(getString(R.string.nenhum_servidor_encontrado))
                }
            }
            mostrarAviso(getString(R.string.procurando_servidor))
        }
        botaoSecundario(getString(R.string.ver_dados_exemplo), cartao) {
            comando(JSONObject().put("cmd", "demo")) { entrou(exemplo = true) }
        }
        rotuloSuave(getString(R.string.senha_guardada_segura), cartao)
    }

    private fun numeroOuNulo(dados: JSONObject, chave: String): Double? {
        if (!dados.has(chave) || dados.isNull(chave)) return null
        val valor = dados.optDouble(chave, Double.NaN)
        return if (valor.isNaN() || valor.isInfinite()) null else valor
    }

    private fun gb(bytes: Double?): String =
        if (bytes == null || bytes.isNaN() || bytes.isInfinite()) {
            getString(R.string.sem_dados)
        } else {
            // Decimal no idioma da tela: 1,5 GB em português e
            // espanhol, 1.5 GB em inglês.
            String.format(localeAtual(), "%.1f GB", bytes / 1_000_000_000.0)
        }

    private fun medidor(
        pai: LinearLayout,
        nome: String,
        valor: String,
        fracao: Float?,
        detalhe: String
    ) {
        val cartao = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            background = fundoArredondado(corCartao, 18, corBorda)
            elevation = dp(1).toFloat()
            setPadding(dp(14), dp(13), dp(14), dp(13))
            layoutParams = LinearLayout.LayoutParams(0, -2, 1f)
        }
        cartao.addView(TextView(this).apply {
            text = nome.uppercase(localeAtual())
            textSize = 11f
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(corSuave)
        })
        cartao.addView(TextView(this).apply {
            text = valor
            textSize = 23f
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(corTexto)
            setPadding(0, dp(3), 0, dp(5))
        })
        if (fracao != null) {
            cartao.addView(ProgressBar(
                this, null, android.R.attr.progressBarStyleHorizontal
            ).apply {
                max = 100
                progress = (fracao.coerceIn(0f, 1f) * 100).toInt()
                progressTintList = ColorStateList.valueOf(corDestaque)
                progressBackgroundTintList = ColorStateList.valueOf(
                    if (temaEscuro) Color.rgb(35, 52, 66) else Color.rgb(226, 234, 240)
                )
                layoutParams = LinearLayout.LayoutParams(-1, dp(7))
            })
        }
        if (detalhe.isNotEmpty()) {
            cartao.addView(TextView(this).apply {
                text = detalhe
                textSize = 12f
                setTextColor(corSuave)
                setPadding(0, dp(6), 0, 0)
            })
        }
        pai.addView(cartao)
    }

    private fun gradeMedidores(
        a: (LinearLayout) -> Unit,
        b: (LinearLayout) -> Unit
    ) {
        val grade = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            layoutParams = LinearLayout.LayoutParams(-1, -2).apply {
                setMargins(0, 0, 0, dp(10))
            }
        }
        a(grade)
        grade.addView(View(this).apply {
            layoutParams = LinearLayout.LayoutParams(dp(10), 1)
        })
        b(grade)
        conteudo.addView(grade)
    }

    /**
     * Reiniciar e desligar o servidor com confirmação em dois
     * toques: o primeiro toque arma o botão e avisa, o segundo
     * manda o comando power ao núcleo. Trocar de tela desarma.
     */
    private fun botaoEnergia(pai: LinearLayout, rotulo: String, acao: String) {
        val botao = Button(this).apply {
            text = rotulo
            textSize = 13.5f
            isAllCaps = false
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(corTexto)
            background = fundoArredondado(corCartao, 14, corBorda)
            stateListAnimator = null
            minHeight = dp(50)
            layoutParams = LinearLayout.LayoutParams(0, -2, 1f)
        }
        botao.setOnClickListener {
            if (energiaPendente != acao) {
                energiaPendente = acao
                botao.text = getString(R.string.confirmar_rotulo, rotulo)
                mostrarAviso(
                    getString(
                        if (acao == "restart") R.string.reiniciar_aviso
                        else R.string.desligar_aviso
                    )
                )
                return@setOnClickListener
            }
            energiaPendente = null
            botao.text = rotulo
            comando(JSONObject().put("cmd", "power").put("action", acao)) { dados ->
                mostrarAviso(
                    TextosNucleo.traduzir(
                        this,
                        dados.optString("message").ifEmpty {
                            getString(
                                if (acao == "restart") R.string.servidor_reiniciando
                                else R.string.servidor_desligando
                            )
                        }
                    )
                )
            }
        }
        pai.addView(botao)
    }

    private fun telaPainel() {
        renderizacaoAtual += 1
        telaAtual = "Painel"
        energiaPendente = null
        atualizarCabecalho(
            getString(R.string.nav_painel),
            getString(
                if (demo) R.string.dados_exemplo else R.string.servidor_conectado
            )
        )
        atualizarBarra()
        conteudo.removeAllViews()
        if (demo) selo(getString(R.string.dados_exemplo))
        val renderizacao = renderizacaoAtual
        comando(JSONObject().put("cmd", "dashboard")) { dados ->
            if (renderizacao != renderizacaoAtual) return@comando
            val nomeServidor = dados.optString("server_name").trim()
                .ifEmpty { null }
            if (!demo && nomeServidor != null) {
                atualizarCabecalho(getString(R.string.nav_painel), nomeServidor)
            }
            val estado = cartao()
            val linhaEstado = linha(estado, divisor = false)
            linhaEstado.addView(pontoEstado(true))
            textosDaLinha(
                linhaEstado,
                if (demo) getString(R.string.servidor_exemplo)
                else nomeServidor ?: getString(R.string.seu_servidor),
                getString(
                    if (demo) R.string.nenhum_servidor_conectado
                    else R.string.conectado
                )
            )
            linhaEstado.addView(botaoPequeno(getString(R.string.atualizar)) { telaPainel() })
            linhaEstado.addView(View(this).apply {
                layoutParams = LinearLayout.LayoutParams(dp(7), 1)
            })
            linhaEstado.addView(botaoPequeno(getString(R.string.trocar)) {
                conectado = false
                demo = false
                barra.visibility = View.GONE
                telaConectar()
            })

            val cpu = numeroOuNulo(dados, "cpu_percent")
            val memUsada = numeroOuNulo(dados, "mem_used_bytes")
            val memTotal = numeroOuNulo(dados, "mem_total_bytes")
            val temp = numeroOuNulo(dados, "temp_celsius")
            val discos = dados.optJSONArray("disks") ?: JSONArray()
            val disco = if (discos.length() > 0) discos.getJSONObject(0) else null
            val discoUsado = disco?.let { numeroOuNulo(it, "used_bytes") }
            val discoTotal = disco?.let { numeroOuNulo(it, "total_bytes") }

            gradeMedidores(
                { grade ->
                    medidor(
                        grade, getString(R.string.cpu),
                        if (cpu == null) getString(R.string.sem_dados) else "${cpu.toInt()}%",
                        cpu?.let { (it / 100.0).toFloat() },
                        ""
                    )
                },
                { grade ->
                    medidor(
                        grade, getString(R.string.memoria), gb(memUsada),
                        if (memUsada != null && memTotal != null && memTotal > 0) {
                            (memUsada / memTotal).toFloat()
                        } else {
                            null
                        },
                        if (memTotal == null) "" else getString(R.string.de_total, gb(memTotal))
                    )
                }
            )
            gradeMedidores(
                { grade ->
                    medidor(
                        grade, TextosNucleo.traduzir(
                            this,
                            disco?.optString("name", getString(R.string.disco))
                                ?: getString(R.string.disco)
                        ),
                        if (discoUsado != null && discoTotal != null && discoTotal > 0) {
                            "${(discoUsado / discoTotal * 100).toInt()}%"
                        } else {
                            getString(R.string.sem_dados)
                        },
                        if (discoUsado != null && discoTotal != null && discoTotal > 0) {
                            (discoUsado / discoTotal).toFloat()
                        } else {
                            null
                        },
                        if (discoUsado != null && discoTotal != null && discoTotal > 0) {
                            getString(R.string.livres, gb(discoTotal - discoUsado))
                        } else {
                            ""
                        }
                    )
                },
                { grade ->
                    medidor(
                        grade, getString(R.string.temperatura),
                        if (temp == null) getString(R.string.sem_dados) else "${temp.toInt()} °C",
                        temp?.let { (it / 100.0).toFloat() },
                        if (temp == null) "" else getString(R.string.dentro_do_normal)
                    )
                }
            )
            for (i in 1 until discos.length()) {
                val extra = discos.getJSONObject(i)
                val cartaoDisco = cartao()
                val linhaDisco = linha(cartaoDisco, divisor = false)
                linhaDisco.addView(iconeColorido("D", corDestaque))
                textosDaLinha(
                    linhaDisco,
                    TextosNucleo.traduzir(this, extra.optString("name", getString(R.string.disco))),
                    getString(
                        R.string.usados_detalhe,
                        gb(numeroOuNulo(extra, "used_bytes")),
                        gb(numeroOuNulo(extra, "total_bytes"))
                    )
                )
            }
            val rede = cartao()
            rotuloForte(getString(R.string.rede_agora), rede)
            val down = numeroOuNulo(dados, "net_down_bps")?.div(1_000_000.0)
            val up = numeroOuNulo(dados, "net_up_bps")?.div(1_000_000.0)
            rotuloSuave(
                if (down == null && up == null) {
                    getString(R.string.sem_dados)
                } else {
                    getString(
                        R.string.download_upload,
                        (down ?: 0.0).toInt(),
                        (up ?: 0.0).toInt()
                    )
                },
                rede
            )
            val energia = LinearLayout(this).apply {
                orientation = LinearLayout.HORIZONTAL
                layoutParams = LinearLayout.LayoutParams(-1, -2)
            }
            botaoEnergia(energia, getString(R.string.reiniciar_servidor), "restart")
            energia.addView(View(this).apply {
                layoutParams = LinearLayout.LayoutParams(dp(10), 1)
            })
            botaoEnergia(energia, getString(R.string.desligar), "shutdown")
            conteudo.addView(energia)
        }
    }

    private fun corDoApp(id: String): Int = when (id.lowercase()) {
        "jellyfin" -> Color.rgb(124, 58, 237)
        "qbittorrent" -> Color.rgb(37, 99, 235)
        "domus" -> corVerde
        "tailscale" -> Color.rgb(51, 65, 85)
        "openclaw" -> Color.rgb(217, 119, 6)
        else -> corDestaque
    }

    private fun telaApps() {
        renderizacaoAtual += 1
        telaAtual = "Apps"
        atualizarCabecalho(getString(R.string.nav_apps), getString(R.string.apps_subtitulo))
        atualizarBarra()
        conteudo.removeAllViews()
        if (demo) selo(getString(R.string.dados_exemplo))
        val renderizacao = renderizacaoAtual
        comando(JSONObject().put("cmd", "apps")) { dados ->
            if (renderizacao != renderizacaoAtual) return@comando
            val lista = dados.optJSONArray("items") ?: JSONArray()
            apps = lista
            if (lista.length() == 0) {
                val vazio = cartao()
                rotuloSuave(getString(R.string.nenhum_app_carregado), vazio)
            }
            val cartao = if (lista.length() > 0) cartao() else null
            for (i in 0 until lista.length()) {
                val app = lista.getJSONObject(i)
                val id = app.optString("id")
                val titulo = app.optString("title", id)
                val rodando = app.optBoolean("running")
                val cartao = cartao!!
                val linhaApp = linha(cartao, divisor = false)
                linhaApp.addView(
                    iconeApp(
                        app,
                        titulo.take(1).uppercase(localeAtual()).ifEmpty { "A" },
                        corDoApp(id)
                    )
                )
                val descricao = when (id.lowercase()) {
                    "jellyfin" -> getString(R.string.filmes_series)
                    "qbittorrent" -> getString(R.string.downloads)
                    "domus" -> getString(R.string.casa_inteligente)
                    "tailscale" -> getString(R.string.acesso_fora_casa)
                    "openclaw" -> getString(R.string.assistente)
                    else -> ""
                }
                textosDaLinha(
                    linhaApp, titulo,
                    listOf(
                        descricao,
                        getString(if (rodando) R.string.ligado else R.string.desligado)
                    )
                        .filter { it.isNotEmpty() }.joinToString(" · ")
                )
                linhaApp.addView(pontoEstado(rodando))
                linhaApp.addView(interruptor(rodando) { marcado ->
                    comando(
                        JSONObject().put("cmd", "app_status").put("id", id)
                            .put("action", if (marcado) "start" else "stop")
                    ) { telaApps() }
                })
                val acoes = LinearLayout(this).apply {
                    orientation = LinearLayout.HORIZONTAL
                    setPadding(dp(53), dp(0), 0, dp(8))
                }
                acoes.addView(botaoPequeno(getString(R.string.reiniciar)) {
                    comando(
                        JSONObject().put("cmd", "app_status").put("id", id)
                            .put("action", "restart")
                    ) { telaApps() }
                })
                acoes.addView(View(this).apply {
                    layoutParams = LinearLayout.LayoutParams(dp(8), 1)
                })
                val caixaLogs = TextView(this).apply {
                    textSize = 11.5f
                    typeface = Typeface.MONOSPACE
                    setTextColor(Color.rgb(183, 228, 199))
                    background = fundoArredondado(Color.rgb(10, 18, 24), 12)
                    setPadding(dp(12), dp(10), dp(12), dp(10))
                    visibility = View.GONE
                    layoutParams = LinearLayout.LayoutParams(-1, -2).apply {
                        setMargins(dp(53), dp(0), 0, dp(10))
                    }
                }
                acoes.addView(botaoPequeno(getString(R.string.ver_logs)) {
                    if (caixaLogs.visibility == View.VISIBLE) {
                        caixaLogs.visibility = View.GONE
                    } else {
                        comando(JSONObject().put("cmd", "app_logs").put("id", id)) { resp ->
                            caixaLogs.text = TextosNucleo.traduzir(
                                this,
                                resp.optString("logs")
                                    .ifEmpty { getString(R.string.sem_logs) }
                            )
                            caixaLogs.visibility = View.VISIBLE
                        }
                    }
                })
                cartao.addView(acoes)
                cartao.addView(caixaLogs)
                if (i < lista.length() - 1) {
                    cartao.addView(View(this).apply {
                        setBackgroundColor(corBorda)
                        layoutParams = LinearLayout.LayoutParams(-1, dp(1))
                    })
                }
            }
            rotuloSuave(getString(R.string.apps_rodape))
        }
    }

    private fun escolherArquivo() {
        val intent = Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
            addCategory(Intent.CATEGORY_OPENABLE)
            type = "*/*"
        }
        startActivityForResult(intent, PEDIDO_ARQUIVO)
    }

    private fun nomeDoArquivo(uri: Uri): String {
        contentResolver.query(uri, null, null, null, null)?.use { cursor ->
            val coluna = cursor.getColumnIndex(OpenableColumns.DISPLAY_NAME)
            if (coluna >= 0 && cursor.moveToFirst()) {
                cursor.getString(coluna)?.let { return it }
            }
        }
        return uri.lastPathSegment?.substringAfterLast('/')
            ?: getString(R.string.arquivo_padrao)
    }

    private fun enviarArquivo(uri: Uri) {
        val nome = nomeDoArquivo(uri)
        val destino = caminho
        progresso.visibility = View.VISIBLE
        mostrarAviso("")
        executor.execute {
            val bytes = try {
                contentResolver.openInputStream(uri)?.use { it.readBytes() }
            } catch (e: Exception) {
                null
            }
            runOnUiThread {
                progresso.visibility = View.GONE
                if (bytes == null) {
                    mostrarAviso(getString(R.string.nao_deu_ler_arquivo))
                    return@runOnUiThread
                }
                if (bytes.size > LIMITE_ENVIO) {
                    mostrarAviso(getString(R.string.arquivo_grande_demais))
                    return@runOnUiThread
                }
                comando(
                    JSONObject().put("cmd", "upload")
                        .put("dir", destino)
                        .put("filename", nome)
                        .put("base64", Base64.encodeToString(bytes, Base64.NO_WRAP))
                ) {
                    mostrarAviso(getString(R.string.arquivo_enviado, nome))
                    telaArquivos()
                }
            }
        }
    }

    /**
     * Backup manual de fotos. Escolha de desenho: destino fixo
     * /DATA/BackupFotos no servidor, em vez da pasta aberta na
     * tela, para o backup não cair em pasta errada por descuido.
     * Se a pasta ainda não existir no servidor, o envio falha com
     * a mensagem do núcleo e nada é marcado como enviado. Os ids
     * do MediaStore já enviados ficam nas preferências, então a
     * próxima rodada manda só o que falta. Limite de segurança:
     * no máximo 50 fotos por rodada, das mais recentes para as
     * mais antigas. Tudo roda fora da tela principal.
     */
    private fun pedirBackupFotos() {
        if (backupRodando) {
            mostrarAviso(getString(R.string.backup_ja_rodando))
            return
        }
        if (demo) {
            mostrarAviso(getString(R.string.entre_servidor_backup))
            return
        }
        val permissao = permissaoFotos()
        if (checkSelfPermission(permissao) == PackageManager.PERMISSION_GRANTED) {
            rodarBackupFotos()
        } else {
            requestPermissions(arrayOf(permissao), PEDIDO_FOTOS)
        }
    }

    private fun rodarBackupFotos() {
        if (backupRodando) return
        backupRodando = true
        progresso.visibility = View.VISIBLE
        mostrarAviso(getString(R.string.procurando_fotos_novas))
        executor.execute {
            val resultado = BackupFotos.executar(this, prefs, ::comandoSync) { progressoFoto ->
                runOnUiThread { mostrarAviso(progressoFoto) }
            }
            runOnUiThread {
                backupRodando = false
                progresso.visibility = View.GONE
                mostrarAviso(resultado.resumo(this))
            }
        }
    }

    private fun permissaoFotos(): String =
        if (Build.VERSION.SDK_INT >= 33) {
            Manifest.permission.READ_MEDIA_IMAGES
        } else {
            Manifest.permission.READ_EXTERNAL_STORAGE
        }

    /** Liga o backup automático, pedindo a permissão de fotos se faltar. */
    private fun ligarBackupAutomatico() {
        if (checkSelfPermission(permissaoFotos()) != PackageManager.PERMISSION_GRANTED) {
            requestPermissions(arrayOf(permissaoFotos()), PEDIDO_FOTOS_AUTO)
            return
        }
        val soCarregando = prefs.getBoolean(BackupAutomatico.CHAVE_CARREGANDO, false)
        if (BackupAutomatico.agendar(this, soCarregando)) {
            mostrarAviso(
                getString(
                    if (soCarregando) R.string.backup_automatico_ligado_carregando
                    else R.string.backup_automatico_ligado
                )
            )
        } else {
            prefs.edit().putBoolean(BackupAutomatico.CHAVE_ATIVO, false).apply()
            mostrarAviso(getString(R.string.nao_deu_agendar_backup))
        }
        if (telaAtual == "Ajustes") telaAjustes()
    }

    /** Ícone de disco rígido desenhado, como na interface web. */
    private fun iconeDisco(): View = object : View(this) {
        private val tinta = android.graphics.Paint(android.graphics.Paint.ANTI_ALIAS_FLAG)
        override fun onDraw(canvas: android.graphics.Canvas) {
            val w = width.toFloat()
            val h = height.toFloat()
            tinta.color = if (temaEscuro) Color.rgb(28, 43, 55) else Color.rgb(224, 240, 247)
            canvas.drawRoundRect(0f, 0f, w, h, dp(13).toFloat(), dp(13).toFloat(), tinta)
            tinta.color = corDestaque
            tinta.style = android.graphics.Paint.Style.STROKE
            tinta.strokeWidth = dp(3).toFloat()
            canvas.drawCircle(w * 0.42f, h * 0.5f, w * 0.24f, tinta)
            tinta.style = android.graphics.Paint.Style.FILL
            canvas.drawCircle(w * 0.42f, h * 0.5f, dp(3).toFloat(), tinta)
            tinta.strokeWidth = dp(4).toFloat()
            tinta.style = android.graphics.Paint.Style.STROKE
            canvas.drawLine(w * 0.58f, h * 0.62f, w * 0.82f, h * 0.82f, tinta)
            tinta.style = android.graphics.Paint.Style.FILL
            canvas.drawCircle(w * 0.82f, h * 0.82f, dp(3).toFloat(), tinta)
        }
    }.apply {
        layoutParams = LinearLayout.LayoutParams(dp(46), dp(46))
    }

    private fun corDaPasta(nome: String): Int = when (nome.lowercase()) {
        "filmes" -> Color.rgb(217, 119, 6)
        "fotos" -> Color.rgb(124, 58, 237)
        else -> Color.rgb(217, 119, 6)
    }


    private fun guardarPasta() {
        prefs.edit()
            .putString(CHAVE_PASTA, caminho)
            .putString(CHAVE_RAIZ, raizAtual)
            .apply()
    }

    /**
     * Seletor de pastas iniciais, igual ao app original: cartões
     * grandes com as pastas do servidor, tocar abre aquela pasta.
     */
    private fun telaPastas() {
        renderizacaoAtual += 1
        telaAtual = "Arquivos"
        escolhendoPasta = true
        atualizarCabecalho(
            getString(R.string.nav_arquivos),
            getString(R.string.arquivos_escolha_subtitulo)
        )
        atualizarBarra()
        conteudo.removeAllViews()
        if (demo) selo(getString(R.string.dados_exemplo))
        rotuloSuave(getString(R.string.toque_disco_pasta))
        val renderizacao = renderizacaoAtual
        comando(JSONObject().put("cmd", "roots")) { dados ->
            if (renderizacao != renderizacaoAtual) return@comando
            val lista = dados.optJSONArray("items") ?: JSONArray()
            if (lista.length() == 0) {
                val vazio = cartao()
                rotuloSuave(getString(R.string.nenhuma_pasta_inicial), vazio)
            }
            for (i in 0 until lista.length()) {
                val item = lista.getJSONObject(i)
                val nomeBruto = item.optString("name").ifEmpty { getString(R.string.pasta) }
                val destino = item.optString("path")
                // Dados e Mídia são os nomes que o núcleo dá para
                // /DATA e /Media; na tela saem no idioma escolhido.
                val nome = when {
                    destino == "/DATA" && nomeBruto == "Dados" ->
                        getString(R.string.dados_pasta)
                    destino == "/Media" && nomeBruto == "Mídia" ->
                        getString(R.string.midia_pasta)
                    else -> nomeBruto
                }
                val cartao = cartao()
                val ehDisco = item.optString("kind") == "disk"
                val linhaPasta = linha(cartao, divisor = false)
                linhaPasta.setPadding(0, dp(8), 0, dp(8))
                if (ehDisco) {
                    linhaPasta.addView(iconeDisco())
                    val usado = numeroOuNulo(item, "used_bytes")
                    val total = numeroOuNulo(item, "total_bytes")
                    val detalhe = if (usado != null && total != null && total > 0) {
                        getString(R.string.usados_detalhe, gb(usado), gb(total))
                    } else {
                        destino
                    }
                    textosDaLinha(linhaPasta, nome, detalhe)
                } else {
                    linhaPasta.addView(
                        iconeColorido(
                            getString(R.string.pasta).take(1),
                            corDaPasta(nomeBruto)
                        )
                    )
                    textosDaLinha(linhaPasta, nome, destino)
                }
                linhaPasta.addView(TextView(this).apply {
                    text = "›"
                    textSize = 24f
                    setTextColor(corSuave)
                })
                if (ehDisco) {
                    val usado = numeroOuNulo(item, "used_bytes")
                    val total = numeroOuNulo(item, "total_bytes")
                    if (usado != null && total != null && total > 0) {
                        val pct = (usado * 100 / total).toInt().coerceIn(0, 100)
                        cartao.addView(ProgressBar(
                            this, null, android.R.attr.progressBarStyleHorizontal
                        ).apply {
                            max = 100
                            progress = pct
                            progressTintList = ColorStateList.valueOf(
                                if (pct >= 90) Color.rgb(220, 38, 38) else corDestaque
                            )
                            progressBackgroundTintList =
                                ColorStateList.valueOf(corBorda)
                            layoutParams = LinearLayout.LayoutParams(-1, dp(6)).apply {
                                setMargins(0, dp(4), 0, dp(2))
                            }
                        })
                        rotuloSuave(getString(R.string.pct_disco_uso, pct), cartao)
                    }
                }
                if (destino.isNotEmpty()) {
                    cartao.isClickable = true
                    cartao.setOnClickListener {
                        registrarPasso()
                        caminho = destino
                        raizAtual = destino
                        escolhendoPasta = false
                        guardarPasta()
                        telaArquivos()
                    }
                }
            }
        }
    }

    private fun telaArquivos() {
        if (escolhendoPasta) {
            telaPastas()
            return
        }
        renderizacaoAtual += 1
        telaAtual = "Arquivos"
        atualizarCabecalho(
            getString(R.string.nav_arquivos),
            getString(R.string.arquivos_enviar_subtitulo)
        )
        atualizarBarra()
        conteudo.removeAllViews()
        if (demo) selo(getString(R.string.dados_exemplo))
        val acoes = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            layoutParams = LinearLayout.LayoutParams(-1, -2).apply {
                setMargins(0, 0, 0, dp(12))
            }
        }
        val enviar = Button(this).apply {
            text = getString(R.string.enviar_arquivo)
            textSize = 14.5f
            isAllCaps = false
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(Color.WHITE)
            background = fundoArredondado(corDestaque, 15)
            stateListAnimator = null
            setPadding(dp(10), dp(14), dp(10), dp(14))
            layoutParams = LinearLayout.LayoutParams(0, -2, 1f)
            setOnClickListener { escolherArquivo() }
        }
        acoes.addView(enviar)
        acoes.addView(View(this).apply {
            layoutParams = LinearLayout.LayoutParams(dp(10), 1)
        })
        val voltar = Button(this).apply {
            text = getString(
                if (caminho != raizAtual) R.string.voltar_uma_pasta
                else R.string.nova_pasta
            )
            textSize = 14.5f
            isAllCaps = false
            typeface = Typeface.DEFAULT_BOLD
            setTextColor(corTexto)
            background = fundoArredondado(Color.TRANSPARENT, 13, corBorda)
            stateListAnimator = null
            setPadding(dp(10), dp(13), dp(10), dp(13))
            layoutParams = LinearLayout.LayoutParams(0, -2, 1f)
            setOnClickListener {
                if (caminho != raizAtual) {
                    caminho = caminho.substringBeforeLast('/', raizAtual)
                    if (caminho.isEmpty() || caminho.length < raizAtual.length) {
                        caminho = raizAtual
                    }
                    guardarPasta()
                    telaArquivos()
                } else {
                    mostrarAviso(getString(R.string.criar_pasta_ainda_nao))
                }
            }
        }
        acoes.addView(voltar)
        conteudo.addView(acoes)
        val linhaPastaAtual = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            layoutParams = LinearLayout.LayoutParams(-1, -2).apply {
                setMargins(0, 0, 0, dp(10))
            }
        }
        linhaPastaAtual.addView(TextView(this).apply {
            text = getString(R.string.pasta_atual, caminho)
            textSize = 12.5f
            setTextColor(corSuave)
            layoutParams = LinearLayout.LayoutParams(0, -2, 1f)
        })
        linhaPastaAtual.addView(botaoPequeno(getString(R.string.pastas)) { registrarPasso(); telaPastas() })
        conteudo.addView(linhaPastaAtual)
        val renderizacao = renderizacaoAtual
        comando(JSONObject().put("cmd", "files").put("path", caminho)) { dados ->
            if (renderizacao != renderizacaoAtual) return@comando
            val lista = dados.optJSONArray("items") ?: JSONArray()
            val cartao = cartao()
            if (lista.length() == 0) {
                rotuloSuave(getString(R.string.esta_pasta_vazia), cartao)
            }
            for (i in 0 until lista.length()) {
                val item = lista.getJSONObject(i)
                val nomeBruto = item.optString("name")
                val nome = nomeDeExemplo(nomeBruto)
                val ultimo = i == lista.length() - 1
                val linhaItem = linha(cartao, divisor = !ultimo)
                if (item.optBoolean("is_dir")) {
                    linhaItem.addView(
                        iconeColorido(
                            getString(R.string.pasta).take(1),
                            corDaPasta(nomeBruto)
                        )
                    )
                    textosDaLinha(linhaItem, nome, getString(R.string.pasta))
                    linhaItem.addView(TextView(this).apply {
                        text = "›"
                        textSize = 20f
                        setTextColor(corSuave)
                    })
                    linhaItem.isClickable = true
                    linhaItem.setOnClickListener {
                        registrarPasso()
                        caminho = item.optString("path", caminho)
                        guardarPasta()
                        telaArquivos()
                    }
                } else {
                    val extensao = nomeBruto.substringAfterLast('.', "").lowercase()
                    val cor = when (extensao) {
                        "mp4", "mkv", "avi", "mov" -> corDestaque
                        "pdf" -> corVerde
                        "jpg", "jpeg", "png", "webp" -> Color.rgb(124, 58, 237)
                        else -> Color.rgb(51, 65, 85)
                    }
                    linhaItem.addView(
                        iconeColorido(nome.take(1).uppercase(localeAtual()).ifEmpty { "A" }, cor)
                    )
                    textosDaLinha(
                        linhaItem, nome,
                        gb(numeroOuNulo(item, "size_bytes"))
                    )
                    linhaItem.addView(botaoPequeno(getString(R.string.baixar)) {
                        comando(
                            JSONObject().put("cmd", "download")
                                .put("path", item.optString("path"))
                        ) { resp ->
                            try {
                                val bytes = Base64.decode(
                                    resp.optString("base64"), Base64.DEFAULT
                                )
                                val destino = java.io.File(
                                    getExternalFilesDir(null),
                                    resp.optString("filename", nomeBruto)
                                )
                                destino.writeBytes(bytes)
                                mostrarAviso(getString(R.string.baixado_para, destino.absolutePath))
                            } catch (e: Exception) {
                                mostrarAviso(
                                    getString(
                                        R.string.nao_deu_salvar,
                                        e.message ?: getString(R.string.erro_desconhecido)
                                    )
                                )
                            }
                        }
                    })
                }
            }
            val backup = cartao()
            rotuloForte(getString(R.string.backup_fotos), backup)
            rotuloSuave(
                getString(
                    R.string.backup_fotos_descricao,
                    PASTA_BACKUP_FOTOS,
                    LIMITE_FOTOS_RODADA
                ),
                backup
            )
            botaoSecundario(getString(R.string.backup_fotos_agora), backup) { pedirBackupFotos() }
            rotuloSuave(getString(R.string.baixar_salva_pasta_app))
        }
    }

    // Nomes de exemplo que o núcleo devolve no modo demonstração,
    // mostrados no idioma da tela. Fora do exemplo, o nome real do
    // servidor passa como veio.
    private fun nomeDeExemplo(nome: String): String {
        if (!demo) return nome
        return when (nome) {
            "Filmes" -> getString(R.string.pasta_filmes)
            "Fotos" -> getString(R.string.pasta_fotos)
            "video-exemplo.mp4" -> getString(R.string.video_exemplo_nome)
            "documento-exemplo.pdf" -> getString(R.string.documento_exemplo_nome)
            else -> nome
        }
    }

    private fun telaAtalhos() {
        renderizacaoAtual += 1
        telaAtual = "Atalhos"
        atualizarCabecalho(getString(R.string.nav_atalhos), getString(R.string.atalhos_subtitulo))
        atualizarBarra()
        conteudo.removeAllViews()
        if (demo) selo(getString(R.string.dados_exemplo))
        val renderizacao = renderizacaoAtual
        comando(JSONObject().put("cmd", "apps")) { dados ->
            if (renderizacao != renderizacaoAtual) return@comando
            val lista = dados.optJSONArray("items") ?: JSONArray()
            apps = lista
            val servicos = listOf(
                Triple("jellyfin", "Jellyfin", getString(R.string.filmes_series)),
                Triple("qbittorrent", "qBittorrent", getString(R.string.downloads)),
                Triple("domus", "Domus", getString(R.string.casa_inteligente))
            )
            val cartao = cartao()
            servicos.forEachIndexed { indice, (id, nome, descricao) ->
                var url: String? = null
                var appServico: JSONObject? = null
                for (i in 0 until lista.length()) {
                    val app = lista.getJSONObject(i)
                    if (app.optString("id") == id) {
                        appServico = app
                        if (!app.isNull("web_url")) {
                            url = app.optString("web_url").ifEmpty { null }
                        }
                    }
                }
                val linhaServico = linha(cartao, divisor = indice < servicos.size - 1)
                linhaServico.addView(
                    iconeApp(
                        appServico,
                        if (id == "qbittorrent") "qB" else nome.take(1),
                        corDoApp(id)
                    )
                )
                textosDaLinha(
                    linhaServico, nome,
                    if (url != null) descricao
                    else getString(R.string.endereco_nao_descoberto, descricao)
                )
                linhaServico.addView(TextView(this).apply {
                    text = "›"
                    textSize = 20f
                    setTextColor(corSuave)
                })
                if (url != null) {
                    linhaServico.isClickable = true
                    val destino = url
                    linhaServico.setOnClickListener {
                        startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(destino)))
                    }
                }
            }
            val porque = cartao()
            rotuloForte(getString(R.string.por_que_atalhos), porque)
            rotuloSuave(getString(R.string.atalhos_explicacao), porque)
        }
    }

    private fun telaAjustes() {
        renderizacaoAtual += 1
        telaAtual = "Ajustes"
        atualizarCabecalho(getString(R.string.nav_ajustes), getString(R.string.ajustes_subtitulo))
        atualizarBarra()
        conteudo.removeAllViews()
        if (demo) selo(getString(R.string.dados_exemplo))
        val cartao = cartao()
        val linhaTema = linha(cartao)
        textosDaLinha(
            linhaTema,
            getString(R.string.tema),
            getString(R.string.tema_descricao)
        )
        linhaTema.addView(botaoPequeno(getString(R.string.alternar)) {
            prefs.edit().putBoolean(CHAVE_TEMA, !temaEscuro).apply()
            aplicarTema()
            telaAjustes()
        })
        val linhaIdioma = linha(cartao)
        textosDaLinha(
            linhaIdioma,
            getString(R.string.idioma_titulo),
            getString(R.string.idioma_descricao)
        )
        val opcoesIdioma = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            setPadding(0, dp(2), 0, dp(11))
        }
        listOf(
            Idioma.SISTEMA to R.string.idioma_sistema,
            Idioma.PORTUGUES to R.string.idioma_portugues,
            Idioma.INGLES to R.string.idioma_english,
            Idioma.ESPANHOL to R.string.idioma_espanol
        ).forEach { (codigo, rotuloId) ->
            val selecionado = Idioma.escolha(this) == codigo
            opcoesIdioma.addView(botaoPequeno(getString(rotuloId)) {
                if (!selecionado) aplicarIdioma(codigo)
            }.apply {
                if (selecionado) {
                    setTextColor(corDestaque)
                    background = fundoArredondado(
                        if (temaEscuro) Color.rgb(18, 48, 62)
                        else Color.rgb(224, 240, 247),
                        12,
                        corDestaque
                    )
                }
                layoutParams = LinearLayout.LayoutParams(0, -2, 1f).apply {
                    setMargins(dp(2), 0, dp(2), 0)
                }
            })
        }
        cartao.addView(opcoesIdioma)
        val linhaConexao = linha(cartao)
        textosDaLinha(
            linhaConexao, getString(R.string.reconectar_automaticamente),
            getString(R.string.reconectar_descricao)
        )
        linhaConexao.addView(interruptor(
            prefs.getBoolean(CHAVE_RECONECTAR, true)
        ) { marcado ->
            val editor = prefs.edit().putBoolean(CHAVE_RECONECTAR, marcado)
            // Ligar na mão rearma a tentativa mesmo depois de sair.
            if (marcado) editor.putBoolean(CHAVE_SAIU, false)
            editor.apply()
            mostrarAviso(
                getString(
                    if (marcado) R.string.reconectar_ligado_aviso
                    else R.string.reconectar_desligado_aviso
                )
            )
        })
        val linhaDigital = linha(cartao, divisor = false)
        if (digitalDisponivel()) {
            textosDaLinha(
                linhaDigital, getString(R.string.desbloqueio_digital),
                getString(R.string.para_abrir_app)
            )
            linhaDigital.addView(interruptor(
                prefs.getBoolean(CHAVE_DIGITAL, false)
            ) { marcado ->
                prefs.edit().putBoolean(CHAVE_DIGITAL, marcado).apply()
                mostrarAviso(
                    getString(
                        if (marcado) R.string.digital_pedida_proxima
                        else R.string.digital_desligado_aviso
                    )
                )
            })
        } else {
            textosDaLinha(
                linhaDigital, getString(R.string.desbloqueio_digital),
                getString(R.string.digital_indisponivel)
            )
            linhaDigital.addView(TextView(this).apply {
                text = getString(R.string.desligado)
                textSize = 13f
                typeface = Typeface.DEFAULT_BOLD
                setTextColor(corTexto)
            })
        }

        val backup = cartao()
        rotuloForte(getString(R.string.backup_automatico_fotos), backup)
        val linhaAuto = linha(backup)
        textosDaLinha(
            linhaAuto, getString(R.string.enviar_fotos_sozinho),
            getString(R.string.a_cada_6_horas)
        )
        linhaAuto.addView(interruptor(
            prefs.getBoolean(BackupAutomatico.CHAVE_ATIVO, false)
        ) { marcado ->
            prefs.edit().putBoolean(BackupAutomatico.CHAVE_ATIVO, marcado).apply()
            if (marcado) {
                ligarBackupAutomatico()
            } else {
                BackupAutomatico.cancelar(this)
                mostrarAviso(getString(R.string.backup_automatico_desligado))
            }
        })
        val linhaCarregando = linha(backup, divisor = false)
        textosDaLinha(
            linhaCarregando, getString(R.string.so_carregando),
            getString(R.string.espera_tomada)
        )
        linhaCarregando.addView(interruptor(
            prefs.getBoolean(BackupAutomatico.CHAVE_CARREGANDO, false)
        ) { marcado ->
            prefs.edit().putBoolean(BackupAutomatico.CHAVE_CARREGANDO, marcado).apply()
            if (prefs.getBoolean(BackupAutomatico.CHAVE_ATIVO, false)) {
                BackupAutomatico.agendar(this, marcado)
                mostrarAviso(
                    getString(
                        if (marcado) R.string.backup_espera_carregar
                        else R.string.backup_pode_sem_carregar
                    )
                )
            }
        })
        rotuloSuave(
            getString(
                R.string.backup_automatico_descricao,
                BackupFotos.PASTA,
                BackupFotos.LIMITE_RODADA
            ),
            backup
        )

        val apoio = cartao()
        rotuloForte(getString(R.string.apoie_farol), apoio)
        rotuloSuave(getString(R.string.apoie_descricao), apoio)
        botaoPrincipal(getString(R.string.apoiar_kofi), apoio) {
            startActivity(
                Intent(
                    Intent.ACTION_VIEW,
                    Uri.parse("https://ko-fi.com/harleynascimento")
                )
            )
        }

        val sobre = cartao()
        rotuloForte(getString(R.string.sobre), sobre)
        val versao = try {
            RustCore.nativeVersion() ?: "0.2.2"
        } catch (e: UnsatisfiedLinkError) {
            "0.2.2"
        }
        rotuloSuave(getString(R.string.sobre_descricao, versao), sobre)
        botaoSecundario(getString(R.string.procurar_atualizacao), sobre) {
            comando(
                JSONObject().put("cmd", "check_update").put("repo", "")
            ) { dados ->
                val mensagem = dados.optString("message")
                when {
                    mensagem.isNotEmpty() -> mostrarAviso(
                        TextosNucleo.traduzir(this, mensagem)
                    )
                    dados.optBoolean("newer") -> {
                        val versaoNova = dados.optString("latest")
                        val urlApk = dados.optString("apk_url")
                        if (urlApk.isEmpty()) {
                            atualizacaoVersao = ""
                            atualizacaoUrl = ""
                            mostrarAviso(
                                getString(R.string.versao_nova_sem_apk, versaoNova)
                            )
                        } else {
                            atualizacaoVersao = versaoNova
                            atualizacaoUrl = urlApk
                            telaAjustes()
                            mostrarAviso(
                                getString(R.string.versao_nova_use_baixar, versaoNova)
                            )
                        }
                    }
                    else -> {
                        atualizacaoVersao = ""
                        atualizacaoUrl = ""
                        mostrarAviso(getString(R.string.ja_versao_mais_nova))
                    }
                }
            }
        }
        if (atualizacaoUrl.isNotEmpty()) {
            rotuloSuave(
                getString(R.string.versao_nova_disponivel, atualizacaoVersao),
                sobre
            )
            botaoPrincipal(
                getString(
                    if (baixandoAtualizacao) R.string.baixando_atualizacao_botao
                    else R.string.baixar_instalar
                ),
                sobre
            ) {
                baixarEInstalarAtualizacao()
            }
        }
        botaoSecundario(getString(R.string.apagar_dados_guardados), sobre) {
            prefs.edit()
                .remove(CHAVE_LOCAL)
                .remove(CHAVE_TAILSCALE)
                .remove(CHAVE_USUARIO)
                .putBoolean(CHAVE_LEMBRAR, false)
                .putBoolean(CHAVE_SAIU, true)
                .apply()
            apagarSenhaGuardada()
            prefs.edit().putBoolean(BackupAutomatico.CHAVE_ATIVO, false).apply()
            BackupAutomatico.cancelar(this)
            mostrarAviso(getString(R.string.dados_apagados_aviso))
            telaAjustes()
        }
        botaoSecundario(getString(R.string.sair_conta), sobre) {
            prefs.edit().putBoolean(CHAVE_SAIU, true).apply()
            comando(JSONObject().put("cmd", "logout")) {
                conectado = false
                demo = false
                barra.visibility = View.GONE
                telaConectar()
            }
        }
    }

    /**
     * Baixa o APK da release e entrega ao instalador do sistema,
     * que pede a confirmação da pessoa. Se faltar a permissão de
     * instalar apps de fora da loja, abre a tela certa do Android
     * com mensagem clara e o botão continua aqui para tentar de novo.
     */
    private fun baixarEInstalarAtualizacao() {
        if (baixandoAtualizacao || atualizacaoUrl.isEmpty()) return
        if (Build.VERSION.SDK_INT >= 26 &&
            !packageManager.canRequestPackageInstalls()
        ) {
            mostrarAviso(getString(R.string.falta_permitir_instalar))
            try {
                startActivity(
                    Intent(
                        Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                        Uri.parse("package:$packageName")
                    )
                )
            } catch (e: Exception) {
                mostrarAviso(getString(R.string.falta_permitir_instalar_manual))
            }
            return
        }
        baixandoAtualizacao = true
        progresso.visibility = View.VISIBLE
        mostrarAviso(getString(R.string.baixando_atualizacao))
        telaAjustes()
        val url = atualizacaoUrl
        executor.execute {
            val erro = try {
                val destino = File(cacheDir, "farol-atualizacao.apk")
                val conexao = URL(url).openConnection() as HttpURLConnection
                conexao.setRequestProperty("User-Agent", "farol")
                conexao.connectTimeout = 30000
                conexao.readTimeout = 60000
                conexao.inputStream.use { entrada ->
                    destino.outputStream().use { saida ->
                        entrada.copyTo(saida)
                    }
                }
                if (destino.length() == 0L) {
                    throw IllegalStateException(getString(R.string.arquivo_baixado_vazio))
                }
                val instalador = packageManager.packageInstaller
                val parametros = PackageInstaller.SessionParams(
                    PackageInstaller.SessionParams.MODE_FULL_INSTALL
                )
                parametros.setAppPackageName(packageName)
                val sessaoId = instalador.createSession(parametros)
                instalador.openSession(sessaoId).use { sessao ->
                    sessao.openWrite("farol-atualizacao.apk", 0, destino.length())
                        .use { saida ->
                            destino.inputStream().use { entrada ->
                                entrada.copyTo(saida)
                            }
                            sessao.fsync(saida)
                        }
                    val intencao = Intent(
                        this, InstaladorAtualizacaoReceiver::class.java
                    ).setAction(InstaladorAtualizacaoReceiver.ACAO)
                    val pendente = PendingIntent.getBroadcast(
                        this,
                        sessaoId,
                        intencao,
                        PendingIntent.FLAG_UPDATE_CURRENT or
                            PendingIntent.FLAG_MUTABLE
                    )
                    sessao.commit(pendente.intentSender)
                }
                null
            } catch (e: Exception) {
                android.util.Log.e("Farol", "Atualização falhou", e)
                e.message ?: getString(R.string.erro_desconhecido)
            }
            runOnUiThread {
                baixandoAtualizacao = false
                progresso.visibility = View.GONE
                telaAjustes()
                mostrarAviso(
                    if (erro == null) {
                        getString(R.string.atualizacao_baixada_confirmar)
                    } else {
                        getString(R.string.nao_deu_baixar_atualizacao, erro)
                    }
                )
            }
        }
    }

    companion object {
        private const val PEDIDO_ARQUIVO = 42
        private const val PEDIDO_FOTOS = 43
        private const val PEDIDO_FOTOS_AUTO = 44
        private const val LIMITE_ENVIO = BackupFotos.LIMITE_ENVIO
        private const val LIMITE_FOTOS_RODADA = BackupFotos.LIMITE_RODADA
        private const val PASTA_BACKUP_FOTOS = BackupFotos.PASTA
        private const val CHAVE_LOCAL = "local_addr"
        private const val CHAVE_TAILSCALE = "tailscale_addr"
        private const val CHAVE_USUARIO = "username"
        private const val CHAVE_LEMBRAR = "lembrar_senha"
        private const val CHAVE_TEMA = "tema_escuro"
        private const val CHAVE_DIGITAL = "desbloqueio_digital"
        private const val CHAVE_RECONECTAR = "reconectar_automatico"
        private const val CHAVE_SAIU = "saiu_da_conta"
        private const val CHAVE_PASTA = "ultima_pasta"
        private const val CHAVE_RAIZ = "pasta_inicial"
    }
}
