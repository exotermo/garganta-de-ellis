# Tecido do espaço-tempo — 2026-10-19 (versão 0.9.0)

## Pedido

"Uma simulação do tecido do espaço em tempo real, com base nos cálculos da relatividade proposta por Einstein, em uma webpage simultânea com a simulação, exibindo a distorção gerada pelo disparo e pelo portal."

## Interpretação adotada

São duas camadas, cada uma tratada pelo regime da relatividade geral que se aplica a ela:

| Camada | Teoria | Escala na página |
|---|---|---|
| **Massas reais:** corpo, arma, dose do disparo, e a energia fictícia do campo como massa `E/c²` | Equações de Einstein no limite de campo fraco: `g₀₀=−(1+2Φ/c²)`, `gᵢⱼ=(1−2Φ/c²)δᵢⱼ` | Log, só ilustrativa; os números ficam no painel |
| **Portal** | Garganta de Ellis, com as equações de Einstein lidas ao contrário: a geometria dita a matéria necessária (densidade negativa, condição de energia nula violada) | Funil em metros reais |

Para o disparo, a "distorção" real é pequena: a dose de 18 g tem `Φ/c²≈−9×10⁻²⁸`. A página mostra esse poço num zoom próprio e mostra no painel o efeito maior, que é a dilatação do tempo pela velocidade (`−v²/2c²≈−9×10⁻¹⁵`).

Para o portal, a página mostra o que a relatividade geral exigiria, sem dizer que o projeto produz isso. O campo fictício é ~10⁻³⁹ dessa exigência.

## Entregue

| Área | Arquivos | Conteúdo |
|---|---|---|
| Núcleo | `crates/portal-core/src/spacetime.rs` | `view`: fontes, relógios, gargantas, Terra, mapa de 64×64 com bordas fixas e zoom de 32×32 do disparo |
| Página | `crates/portal-render/src/spacetime.html`, `spacetime_page.rs` | HTML único, sem bibliotecas externas. Superfície 3D em canvas que gira com mouse ou toque, camadas ligáveis, painel com os números e estado embutido |
| Servidor | `crates/portal-desktop/src/spacetime_web.rs`, `main.rs` | `--spacetime-web [ADDR]`: `/`, `/state.json` e `/events` (SSE) a 10 Hz, só com `std::net` |
| CLI | `crates/portal-cli/src/main.rs`, `scripts/run.sh` | `spacetime --at T [--html arquivo]` |
| Matemática | [família 50](../../matematica/50-tecido-espaco-tempo/README.md) e [visualizador](../../matematica/index.xhtml#50-tecido-espaco-tempo) | Métrica de campo fraco, esfera uniforme, `r_s`, desvio da luz, relógios, Ellis com `ρc²`, `p_r`, `p_t` e NEC, integral `−πc⁴b/(2G)`, embedding e Terra |
| Manual | [tecido-espaco-tempo.md](../../tecido-espaco-tempo.md) | Uso, leitura, arquitetura e limites |

Nenhuma dependência nova. A simulação não muda, e a física de passo fixo continua idêntica. Os perfis só ganharam a versão 0.9.0, que é exigida pelo replay.

## Verificações nesta máquina

- [Checagem completa](checagem.txt): `bash scripts/check.sh --offline` — formatação, Clippy com avisos como erros e **96 testes automáticos** passaram; os 6 gráficos ficaram ignorados. Os testes novos são:
  - **núcleo** ([spacetime.rs](../../../crates/portal-core/tests/spacetime.rs)): continuidade do potencial; integral numérica da energia da garganta contra `−πc⁴b/(2G)`, com erro relativo de 10⁻⁹; `ρc²+p_r<0`; embedding e inclinação `1/√3` em `r=2b`; poços em repouso; dose em voo com `E/c²` e `−v²/2c²`; zoom do disparo; as duas gargantas do par estável; mapa fixo;
  - **página:** estado embutido uma vez, `</` escapado e nenhum recurso externo;
  - **servidor:** página, `/state.json`, 404 e duas mensagens SSE seguidas depois de `publish`.
- [Suíte gráfica](gpu.txt): os **6 testes gráficos** passaram (llvmpipe). A entrega não muda shaders.
- [Build release](build.txt): `portal-desktop` e `portal-cli` 0.9.0, `--locked --offline`.
- CLI `spacetime` no perfil `config/network/traversal.toml`, com [saída de erro](cli-stderr.txt):

  | Estado | JSON | Página | Captura |
  |---|---|---|---|
  | Parado (`--at 0`) | [estado](estado-parado.json) | [página](pagina-parado.html) | [captura](arquivo-parado.png) |
  | Dose em voo (`--at 2.32`) | [estado](estado-dose-em-voo.json) | [página](pagina-dose-em-voo.html) | [captura](arquivo-dose-em-voo.png) |
  | Par estável para ALPHA (`--at 6`) | [estado](estado-estavel.json) | [página](pagina-estavel.html) | [captura](arquivo-estavel.png) |

  As capturas foram feitas com `firefox --headless --screenshot` em 1400×860.
- **Página ao vivo.** Um teste temporário, `#[ignore]`, foi acrescentado a `spacetime_web.rs`. Ele subiu o servidor real em `127.0.0.1:8791` e publicou os três estados acima, alternando a cada 2 s por 60 s ([registro](ao-vivo-servidor.txt)). O Firefox sem janela abriu `http://127.0.0.1:8791/` e capturou:
  - [captura 1](ao-vivo-1.png): `STABLE`;
  - [captura 2](ao-vivo-2.png): `IDLE`, com o indicador **ao vivo**.

  O teste foi removido depois; o `md5` do arquivo restaurado é igual ao da cópia de antes.
- [Verificador documental desta entrega](verify-docs.py), [resultado](docs-verification.json):
  - 50 famílias, MathML igual ao visualizador;
  - links locais;
  - exemplos aritméticos, incluindo 17 da família 50;
  - grava apenas nesta pasta.

Não houve teste com a janela do desktop aberta junto da página, nem na Radeon, por RDP ou pelo celular.

## Números de referência (estado estável, ALPHA)

- Corpo de 75 kg:
  - `r_s=1,114×10⁻²⁵ m`;
  - `Φ/c²=−2,53×10⁻²⁵` na superfície.
- Dose:
  - `Φ/c²=−8,74×10⁻²⁸`, ~290 vezes mais raso que o corpo;
  - relógio em voo `−8,7×10⁻¹⁵`.
- Terra: olhos contra pés `1,77×10⁻¹⁶`, ou 5,58 ns por ano.
- Garganta com `b=0,95 m`:
  - `ρc²=−5,34×10⁴² J/m³`;
  - `E=−1,81×10⁴⁴ J`, ≈1,06 Júpiter em `|E|/c²`;
  - funil de 1,96 m;
  - campo fictício de 1,62 MJ, ou `8,9×10⁻³⁹` de `|E|`.

## Pendências

- Abrir `bash scripts/run.sh desktop --config config/handheld/co2.toml --mouse-controls --backend vulkan --spacetime-web` e a página lado a lado. Conferir a atualização durante carga, voo, abertura e travessia.
- Ficam fora: ondas gravitacionais e propagação retardada, solução conjunta de campo fraco e garganta, garganta elíptica na parede e dinâmica de formação.
