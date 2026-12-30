# 56 — Som sintetizado e espacialização

**Categoria:** física aplicada à espacialização e síntese artística, introduzidas na 0.11.0. [MathML](equacoes.mml) · [visualizar](../index.xhtml#56-som-sintetizado).

Todo o som é gerado no código, sem gravações:

- `Director` transforma o snapshot e os eventos do núcleo em sinais sonoros;
- `Synth` gera amostras estéreo de forma determinística;
- o desktop toca essas amostras na placa de som (cpal) ou grava num WAV (`--audio-out`).

O núcleo continua sem áudio.

A **forma** da espacialização segue a acústica: velocidade do som pela temperatura, atraso de propagação, espalhamento esférico e pan de potência constante. Já os **timbres** são artísticos: envelopes, filtros e frequências escolhidos para soar plausíveis, não medidos. A perda de agudos com a distância também é uma aproximação artística.

## Símbolos e unidades

| Símbolo | Significado | Unidade |
|---|---|---|
| `T` | temperatura do ar (`environment.temperature_c`) | °C |
| `c` | velocidade do som | m/s |
| `r` | distância da fonte ao ouvinte (câmera) | m |
| `r₀` | distância de nível pleno, `REFERENCE_M = 1` | m |
| `g` | ganho por espalhamento | — |
| `p` | cosseno lateral, `p = d̂ · direita` | — |
| `L`, `R` | ganhos dos canais | — |
| `τ` | atraso de propagação | s |
| `f_c` | corte do passa-baixa da distância | Hz |
| `St` | número de Strouhal do assobio do jato, 0,2 | — |
| `d`, `v` | diâmetro e velocidade do jato | m, m/s |
| `E` | energia cinética da dose | J |

## Equações

1. **Velocidade do som** no ar seco (gás ideal), aproximação usual: `c = 331,3 √(1 + T/273,15)` m/s.
2. **Espalhamento esférico:** `g = r₀ / max(r, r₀)`. O nível cai 6 dB a cada dobro de distância, e dentro de 1 m fica pleno, para não divergir.
3. **Pan de potência constante:** `θ = (p+1)π/4`, `L = g cos θ`, `R = g sin θ`. Então `L² + R² = g²` em qualquer direção.
4. **Atraso** `τ = r/c`, aplicado no início de cada som. As fontes contínuas (zumbido, assobio) não acompanham a variação do atraso.
5. **Ar** (artístico): passa-baixa de um polo com `f_c = 16 kHz / (1 + r/25 m)`.
6. **Assobio do jato** em voo: `f = St·v/d`, com `d = 2√(V/(π v t_d))`, a [família 53](../53-jato-respingo/README.md).
7. **Impacto:** nível `√(E/27 J)`, limitado a `[0,15; 1]`, com `E = ½ ρ V v²`. A amplitude acompanha a raiz da energia.
8. **Chiado do CO₂:** dura `t = t_d + 0,06 + m_gás/0,02` s (artístico: descarga mais esvaziamento da câmara). O nível vem de `√(E/27 J)`.
9. **Passos:** um a cada `0,415·h` m andados no chão (passada típica). O pouso soa quando o corpo chega ao chão vindo a mais de 1,5 m/s.
10. **Vento:** nível `∝ (v/12)²`, com rajadas lentas pela margem `(v_max − v)/v_max` do clima. Chuva: cliques a uma taxa de `30·P` por segundo, com a precipitação `P` em mm/h, até 600/s.
11. **Pausa ou perda de foco:** o ganho geral vai a `0,25` (−12 dB), com constante de 0,3 s.

## Sons

| Grupo | Sons | Disparado por |
|---|---|---|
| Arma | gatilho, válvula, chiado do gás, regulador (CO₂), mola, bipes (pronto, cápsula baixa), recusa | `ShotFired`, `PropellantUsed`, solução de tiro convergida, `CommandRejected` |
| Líquido | assobio em voo, impacto, respingo granular | projétil no snapshot, `Impact`, `ObstacleImpact`, erro no chão, contagem de respingos do fluido |
| Portal | subida de carga, varredura da abertura, zumbido, colapso, passagem | estados `Charging`, `Opening`, `Stable`, `Collapsing`; travessias do corpo |
| Ambiente | ruído de sala, vento, chuva, passos, pouso | clima do snapshot e o corpo do jogador |

## Hipóteses e limites

- Não há reflexões, reverberação, oclusão por sólidos nem efeito Doppler.
- O atraso só vale no início do som.
- O pan é estéreo simples, sem HRTF.
- Os timbres não foram comparados com gravações de uma arma de CO₂ real. A homologação de nível sonoro fica para a etapa final, junto com as outras medições.

## Exemplo

Ar a 20 °C:

- `c = 331,3·√(1 + 20/273,15) = 343,21 m/s`.
- Um impacto a 34,32 m chega `τ = 0,1000 s` depois. A 4 m, `g = 0,25` (−12,04 dB). A 25 m, `f_c = 8000 Hz`.
- **Disparo do perfil CO₂:** 30 ml a 38,784 m/s, `t_d = 12 ms`, `m_gás = 0,63634 g`.
  - Jato: `d = 9,0594 mm` e assobio `f = 0,2·38,784/0,0090594 = 856,20 Hz`.
  - Energia: `E = ½·0,036·38,784² = 27,075 J`, então o nível do impacto é pleno.
  - Chiado: `t = 0,012 + 0,06 + 0,00063634/0,02 = 0,10382 s`.
- **Corpo de 1,75 m:** passada de 0,72625 m, então a 1,4 m/s são 1,928 passos por segundo.

## Código e testes

Código:

- `speed_of_sound`, `spatial`, `Director`, `Synth` e `wav_bytes` em [audio.rs](../../../crates/portal-render/src/audio.rs);
- `Track`, saída na placa de som e `--audio-out` em [audio.rs do desktop](../../../crates/portal-desktop/src/audio.rs).

Testes em [tests/audio.rs](../../../crates/portal-render/tests/audio.rs):

- velocidade do som;
- pan, `1/r`, atraso e corte;
- impacto distante chegando em `r/c` do lado certo;
- duração do chiado;
- nível por energia, Strouhal e volume zero;
- redução na pausa e fim das vozes;
- disparo de ponta a ponta determinístico;
- cabeçalho WAV.
