# Perspectiva da passagem e visão pelo verso — 2026-10-18

Correção visual local sobre **0.7.2**, sem mudar versão, dependências, núcleo, controles ou perfis de uso. O relato veio de uma gravação fornecida pelo usuário, `Gravação_de_tela_20261018_155359.webm`, com 36,262 s. O vídeo mostra BETA, uma volta por trás da parede e avanço do contador de travessias; não registra o nome do adaptador gráfico usado na janela.

## Diagnóstico

Havia dois comportamentos distintos:

1. As duas faces de cada boca permitem visão e travessia. Olhar pelo verso consulta a região oposta da boca remota. A transformação `Mouth::map_direction`, reproduzida em `network.wgsl`, é uma rotação que preserva orientação espacial. Essa regra permanece, enquanto a preferência sobre fechar o verso não for definida.
2. O campo visual de `rift.wgsl` deslocava também os raios dentro da abertura conectada. Esse campo admite dobras; aplicado à imagem remota, produzia trechos invertidos e duplicados do piso. Desativá-lo na mesma pose removeu o defeito. Esse é o comportamento corrigido.

Comparação reproduzida sem janela:

| Antes, com o defeito | Após a correção |
|---|---|
| ![Interior deformado](antes.png) | ![Perspectiva interna preservada](depois.png) |

A [referência com todo o campo desativado](referencia-sem-distorcao.png) permite conferir a perspectiva. O [perfil de reprodução](repro-verso.toml) mantém a câmera atrás da entrada e atribui a ALPHA a posição/orientação de BETA, porque o exportador de quadro dispara no destino inicial. É um perfil de diagnóstico separado; `config/network/traversal.toml` permanece igual.

## Correção

`rift_at` conserva o raio original quando há par conectado e a amostra original ou deformada toca a abertura, com margem normalizada de 1,1. A margem cobre a ondulação máxima da borda (0,065). Verificar os dois pontos também impede que a distorção externa amostre uma segunda cópia da saída. O campo continua atuando fora dessa região; borda, brilho e modulação de cor permanecem.

O novo teste `connected_aperture_keeps_the_unwarped_perspective_from_both_faces` compara um trecho central da imagem com a referência sem campo, nas duas faces das duas bocas e com saída girada em 90°. Também exige alterações fora desse trecho, para que desativar todo o efeito não seja uma correção aceita. Antes do ajuste, 798 dos 800 pixels do primeiro trecho diferiam além da tolerância de um nível por canal; depois, todos os quatro pontos de vista passaram.

Arquivos principais: [shader](../../../crates/portal-desktop/src/rift.wgsl), [teste GPU](../../../crates/portal-desktop/src/gpu.rs), [família MathML 39](../../matematica/39-campo-distorcao/README.md) e sua cópia no [visualizador](../../matematica/index.xhtml). A referência Rust do potencial continua calculando o mesmo campo; a seleção do raio pertence à composição GPU.

## Verificações nesta máquina

- A toolchain local agora está disponível: Cargo 1.99.1, toolchain fixada pelo projeto e dependências em cache.
- [Checagem inicial](checagem-inicial.txt): formatação, Clippy e 72 testes automáticos passaram antes das alterações.
- [GPU inicial](gpu-inicial.txt): os quatro testes gráficos anteriores passaram.
- [Regressão antes](regressao-antes.txt): o novo teste falhou com o shader original, confirmando a reprodução.
- [Regressão depois](regressao-depois.txt): o novo teste passou após a correção.
- [Checagem final](checagem-final.txt): formatação, Clippy com avisos como erros e **72 testes automáticos** passaram; os cinco gráficos ficaram ignorados nessa checagem normal.
- [Suíte gráfica final](gpu-final.txt): **cinco testes passaram**, incluindo a regressão, ida/volta corporal, oclusão, pausa, orientação remota e distorção externa.
- [Build release](build.txt): `portal-desktop` recompilado com sucesso, preservando lockfile/toolchain. O binário da janela precisa ser reaberto para usar o shader corrigido.
- [Quadro corrigido](depois.json): exportado em 480×320, com leitura repetida idêntica sem avançar a simulação. A comparação visual mostra o piso contínuo na abertura e a parede ainda deformada no exterior. [Resumo estruturado](summary.json).

O [adaptador enumerado](adaptadores.json) é **llvmpipe/Mesa 26.1.4, LLVM 22.1.8, Vulkan, tipo CPU**. A sessão do agente continua sem `/dev/dri`; esses testes são gráficos por software, sem janela. Não constituem teste na Radeon, validação de FPS, integração RDP ou homologação física. A validação interativa da correção ainda depende de reabrir o aplicativo no PC.

O verificador documental existente foi executado com a saída redirecionada para [um resultado novo](docs-verification.json), preservando os resultados históricos. Ele confere as 46 famílias MathML, a igualdade com o visualizador, os links locais e os exemplos aritméticos.

## Reproduzir e retestar

Fechar a janela antiga e abrir novamente a partir da raiz:

```bash
bash scripts/run.sh desktop --config config/network/traversal.toml \
  --mouse-controls --backend vulkan
```

Selecionar BETA com Tab antes de disparar; clicar a roda/Enter; aguardar STABLE. Olhar a abertura de frente e por trás: a visão remota deve manter a perspectiva do piso, embora a região observada dependa da face. Atravessar e voltar continua possível; conferir `CROSSED` e os eventos `human_traversal`.

Exportar um quadro comparável em uma pasta de saída própria:

```bash
bash scripts/run.sh desktop --gpu-render \
  --config docs/pesquisa/verso-portal-2026-10-18/repro-verso.toml \
  --at 5 --backend vulkan --fallback --no-optics \
  --output output/previews/verso-corrigido.png
```

Esse último comando solicita software explicitamente. Para a janela do PC, usar o primeiro comando e conferir o relatório do adaptador selecionado.
