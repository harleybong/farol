package app.farol

import android.content.Context
import android.content.res.Configuration
import java.util.Locale

/**
 * Idioma do Farol no Android: português, inglês e espanhol.
 *
 * Por padrão segue o idioma do sistema. Nos Ajustes a pessoa pode
 * fixar um dos três; a escolha fica nas preferências e vale para a
 * tela, para o aviso do instalador de atualização e para o backup
 * de fotos em segundo plano. Os textos moram em res/values,
 * res/values-pt, res/values-en e res/values-es, com as mesmas
 * chaves nos três idiomas.
 */
object Idioma {
    const val CHAVE = "idioma"
    const val SISTEMA = "sistema"
    const val PORTUGUES = "pt"
    const val INGLES = "en"
    const val ESPANHOL = "es"

    /** Escolha guardada, ou sistema quando ainda não há escolha. */
    fun escolha(contexto: Context): String {
        val guardado = contexto
            .getSharedPreferences("farol", Context.MODE_PRIVATE)
            .getString(CHAVE, SISTEMA)
        return when (guardado) {
            PORTUGUES, INGLES, ESPANHOL -> guardado
            else -> SISTEMA
        }
    }

    /**
     * Contexto com o idioma escolhido aplicado. No modo sistema
     * devolve o próprio contexto, para o Android resolver pelos
     * recursos do aparelho e cair no português, que é o padrão,
     * quando o sistema está em outro idioma.
     */
    fun aplicar(contexto: Context): Context {
        val codigo = escolha(contexto)
        if (codigo == SISTEMA) return contexto
        val configuracao = Configuration(contexto.resources.configuration)
        configuracao.setLocale(Locale(codigo))
        return contexto.createConfigurationContext(configuracao)
    }

    /**
     * Aplica a escolha na tela já aberta, sem recriar a atividade:
     * sessão, pilha do voltar, pasta aberta e backup em andamento
     * continuam como estão e só os textos são redesenhados.
     */
    fun aplicarNaTela(contexto: Context) {
        val codigo = escolha(contexto)
        val recursos = contexto.resources
        val configuracao = Configuration(recursos.configuration)
        if (codigo == SISTEMA) {
            // Volta ao idioma do sistema, que a configuração do
            // aparelho traz na lista de idiomas preferidos.
            val sistema = Locale.getDefault()
            configuracao.setLocale(
                when (sistema.language) {
                    PORTUGUES, INGLES, ESPANHOL -> sistema
                    else -> Locale(PORTUGUES)
                }
            )
        } else {
            configuracao.setLocale(Locale(codigo))
        }
        @Suppress("DEPRECATION")
        recursos.updateConfiguration(configuracao, recursos.displayMetrics)
    }
}

/**
 * Traduz as mensagens conhecidas que o núcleo Rust devolve em
 * português, para o aviso sair no idioma da tela sem mexer no
 * núcleo, que é compartilhado com o Windows. Mensagem desconhecida
 * passa como veio, por exemplo um detalhe do servidor.
 */
object TextosNucleo {

    fun traduzir(contexto: Context, mensagem: String): String {
        val ctx = Idioma.aplicar(contexto)
        fun texto(id: Int, vararg args: Any): String = ctx.getString(id, *args)
        fun prefixo(inicio: String): String? =
            if (mensagem.startsWith(inicio)) {
                mensagem.removePrefix(inicio)
            } else {
                null
            }
        return when (mensagem) {
            "Usuário ou senha não conferem." ->
                texto(R.string.nucleo_erro_credenciais)
            "O servidor não devolveu o token de acesso." ->
                texto(R.string.nucleo_erro_sem_token)
            "Informe o endereço do servidor." ->
                texto(R.string.nucleo_erro_sem_endereco)
            "Ação de energia desconhecida." ->
                texto(R.string.nucleo_erro_energia_desconhecida)
            "O servidor não devolveu os dados do painel." ->
                texto(R.string.nucleo_erro_sem_painel)
            "Arquivo codificado inválido." ->
                texto(R.string.nucleo_erro_arquivo_codificado)
            "Comando ilegível." ->
                texto(R.string.nucleo_erro_comando_ilegivel)
            "Sessão não encontrada." ->
                texto(R.string.nucleo_erro_sessao)
            "Informe o nome do arquivo." ->
                texto(R.string.nucleo_erro_sem_nome_arquivo)
            "Informe o nome do compartilhamento." ->
                texto(R.string.nucleo_erro_sem_compartilhamento)
            "Entre no servidor primeiro." ->
                texto(R.string.nucleo_erro_entre_primeiro)
            "Disco do sistema (exemplo)" ->
                texto(R.string.disco_sistema_exemplo)
            "Disco" -> texto(R.string.disco)
            else -> prefixo("Ação desconhecida: ")?.let {
                texto(R.string.nucleo_erro_acao_desconhecida, it)
            } ?: prefixo("Não deu para ler os logs: ")?.let {
                texto(R.string.nucleo_erro_ler_logs, it)
            } ?: prefixo("Comando inválido: ")?.let {
                texto(R.string.nucleo_erro_comando_invalido, it)
            } ?: prefixo("Comando desconhecido: ")?.let {
                texto(R.string.nucleo_erro_comando_desconhecido, it)
            } ?: prefixo("Não deu para falar com o servidor: ")?.let {
                texto(R.string.nucleo_erro_falar_servidor, it)
            } ?: prefixo("Resposta de login inesperada: ")?.let {
                texto(R.string.nucleo_erro_resposta_login, it)
            } ?: prefixo("Resposta inesperada do servidor: ")?.let {
                texto(R.string.nucleo_erro_resposta_servidor, it)
            } ?: prefixo("Falha ao baixar o arquivo: ")?.let {
                texto(R.string.nucleo_erro_baixar_arquivo, it)
            } ?: prefixo("Resposta inesperada do GitHub: ")?.let {
                texto(R.string.nucleo_erro_resposta_github, it)
            } ?: erroDoServidor(ctx, mensagem)
            ?: logDeExemplo(ctx, mensagem)
            ?: mensagem
        }
    }

    // "O servidor respondeu com erro 500." e a variante com o
    // trecho da resposta depois dos dois pontos.
    private fun erroDoServidor(contexto: Context, mensagem: String): String? {
        val inicio = "O servidor respondeu com erro "
        if (!mensagem.startsWith(inicio)) return null
        val resto = mensagem.removePrefix(inicio)
        val codigo = resto.takeWhile { it.isDigit() }
        if (codigo.isEmpty()) return null
        val depois = resto.removePrefix(codigo)
        return when {
            depois == "." ->
                contexto.getString(R.string.nucleo_erro_servidor_codigo, codigo)
            depois.startsWith(": ") ->
                contexto.getString(
                    R.string.nucleo_erro_servidor_codigo_detalhe,
                    codigo,
                    depois.removePrefix(": ")
                )
            else -> null
        }
    }

    // Log de exemplo do modo demonstração: "[exemplo] jellyfin ...".
    private fun logDeExemplo(contexto: Context, mensagem: String): String? {
        val inicio = "[exemplo] "
        val fim = " iniciado e respondendo."
        if (!mensagem.startsWith(inicio) || !mensagem.endsWith(fim)) return null
        val id = mensagem.removePrefix(inicio).removeSuffix(fim)
        if (id.isEmpty()) return null
        return contexto.getString(R.string.logs_exemplo, id)
    }
}
