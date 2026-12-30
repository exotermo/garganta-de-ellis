# Líquido realista, portal em qualquer superfície e som — 2026-12-29/30 (versão 0.11.0)

## Pedido

Depois da 0.10.0, o autor relatou: "os travamentos pararam, mas a simulação de líquido não está realista; também não é possível atirar no chão; não existe som de disparo, da arma, ambiente".

Nas respostas às perguntas, o autor detalhou cada ponto:

- **Líquido:** impacto sem respingo, quantidade pequena e jato fino demais.
- **Superfícies:** o portal deve abrir em qualquer superfície.
- **Som:** usar `cpal`, com sons sintetizados no código.

## Entregue

| Área | Família | Conteúdo |
|---|---|---|
| Líquido | [53](../../matematica/53-jato-respingo/README.md), [54](../../matematica/54-pelicula-escoamento/README.md) | Quebra do jato (Pilch–Erdman, Reitz, Reitz–Bracco), respingo de Mundo (só com `Oh<1`), mancha de Laan desenhada como calota pousada, gel de Herschel–Bulkley que para até ~5 mm e escorre acima disso, absorção da película pela boca. Dose de CO₂ de 30 ml em 12 ms (jato de ~9 mm), com 768 partículas |
| Superfícies | [55](../../matematica/55-portal-superficies/README.md) | `portal.surfaces="any"`: chão e faces das caixas, com o eixo longo seguindo o tiro nas faces horizontais. Encaixe exato da elipse e deslize em grade de 2 cm. Previsão, avaliação, telêmetro e Newton miram a face real. Queda pela boca no chão; a saída por uma boca no chão exige `v²≥2gh` (`too_slow_to_rise`). Shaders na base da boca |
| Som | [56](../../matematica/56-som-sintetizado/README.md) | `Director` e `Synth` puros em `portal-render`; `Speaker` (cpal) e `Track` no desktop; `--audio-out`, `--mute` e `--volume`; redução de 12 dB na pausa ou fora de foco; sem dispositivo, segue em silêncio. [Manual](../../som.md) |

As três etapas foram entregues em branches `feature/*`, cada uma com o CI verde antes do merge em `develop`.

## O que foi executado nesta máquina

| Verificação | Resultado | Arquivo |
|---|---|---|
| `bash scripts/check.sh --offline` | formatação e Clippy sem avisos; **123 testes passam**, 9 ignorados | [check.txt](check.txt) |
| `cargo test -p portal-desktop -- --ignored --test-threads=1` | 7 testes gráficos e 1 de dispositivo de som passam | [gpu.txt](gpu.txt) |
| `python3 -I scripts/verify-docs.py` | 56 famílias, 159 exemplos numéricos, `errors: []` | [docs-verification.json](docs-verification.json) |
| Medição do fluido (`liquid_perf`, release) | média de 1,8 ms; pior quadro de 19,5 a 22,3 ms | [perf.txt](perf.txt), [perf-todos.txt](perf-todos.txt) |
| `--gpu-demo` do fluido, RX 580 (RADV), sem janela | quadros de impacto, respingo e mancha | [quadros/fluido-rx580.jpg](quadros/fluido-rx580.jpg) |
| `--gpu-demo` do portal no chão, RX 580 (RADV), sem janela | fenda na direção do tiro, elipse no piso, lente em volta | [quadros/portal-chao-rx580.jpg](quadros/portal-chao-rx580.jpg) |
| `--gpu-demo --audio-out` | WAV de 1,925 s com disparo, impacto, abertura e zumbido | [som-disparo-gpu-demo.wav](som-disparo-gpu-demo.wav) |
| `--walk-demo --audio-out` (traversal.toml) | `passed: true`; WAV de 13,5 s, não incluído (2,6 MB) | resumo abaixo |

**Cabeçalhos do ALSA.** O pacote `alsa-lib-devel` não estava instalado nesta máquina. Para compilar e testar o desktop localmente, usou-se um `alsa.pc` temporário fora do repositório, por `PKG_CONFIG_PATH` só no comando, apontando para a biblioteca de execução `libasound.so.2` que já existia. Nada foi instalado e nenhuma configuração global mudou. O CI instala o `libasound2-dev` real e passou nos quatro jobs. Para compilar normalmente, o autor deve instalar `alsa-lib-devel`.

**Dispositivo de som.** O teste `the_default_device_drains_the_queue_at_volume_zero` abriu a saída padrão (48 kHz, 2 canais, f32) com volume zero, e o callback consumiu as 24 000 amostras da fila em 0,6 s. Nenhum som foi ouvido nesta verificação.

## Medição do fluido (diagnóstico de desenvolvimento, não homologação)

Perfil [co2.toml](../../../config/handheld/co2.toml), 30 quadros/s, release, sem janela.

| Versão | Partículas por disparo | Média | Pior quadro | Registro |
|---|---|---|---|---|
| 0.10.0 | 384 (15 ml) | 1,51 ms | 23,44 ms | [fluido-portal-borda](../fluido-portal-borda-2026-12-29/README.md) |
| 0.11.0 | 768 (30 ml) | 1,78–1,82 ms | 19,48–22,27 ms | [perf.txt](perf.txt) |

Os piores quadros caem em voo e no impacto, com as 768 partículas ativas: em `perf-todos.txt`, o fluido leva 17,4 e 19,2 ms em voo e 18,1 ms no impacto. Ficam dentro do orçamento de 33 ms do quadro a 30 quadros/s, mas acima de 16 ms. Com o dobro de partículas, a média subiu 0,3 ms, e o pior quadro ficou parecido.

## Som do `walk-demo` (RMS em janelas de 0,25 s)

| Momento | O que se ouve | RMS |
|---|---|---|
| 0–2,2 s | carga subindo | 0,004 → 0,029 |
| 2,25 s | disparo (chiado e válvula) | 0,095, pico 0,39 |
| 5,5–7,0 s | aproximação do portal (zumbido crescente) | 0,04 → 0,10 |
| ~7,3 s | primeira passagem | pico 0,44 |
| 7,75–10 s | do lado da saída, longe da boca de entrada | ~0,01, com passos como picos de 0,05–0,07 |
| ~10,5 s | volta pela boca | 0,16, pico 0,53 |

Nenhum trecho satura: o pico máximo foi 0,53, e o limitador suave `tanh` impede o corte duro.

## O que não foi testado

- **Janela real, RDP e celular:** não foram abertos. A recusa por velocidade (`too_slow_to_rise`) só foi verificada nos testes.
- **Som:** não foi ouvido. Os timbres são artísticos e não foram comparados com gravações.
- **Testes gráficos:** usaram o adaptador do `Gpu::new` com fallback permitido. Os quadros da RX 580 vieram dos modos sem janela, não de uma sessão com FPS medido.
- **Medições físicas e homologação:** ficam para a etapa final, por decisão do autor.
