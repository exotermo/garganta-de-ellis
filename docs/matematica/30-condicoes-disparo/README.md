# 30 — Envelope de condições para disparo

**Categoria:** regras configuráveis de operação da simulação. [MathML](equacoes.mml) · [visualizar](../index.xhtml#30-condicoes-disparo).

`C` reúne os predicados de temperatura, vento, precipitação, distância, visibilidade, alvo, trajetória e espaço para abertura. Cada `C_*` é booleano; temperatura nesta pasta usa °C, distâncias usam metros e vento usa m/s. `enabled` ativa a exigência do envelope; `permitted` expressa a decisão.

```text
C = C_T ∧ C_wind ∧ C_precip ∧ C_range ∧ C_visibility
    ∧ C_target ∧ C_path ∧ C_surface
T_min ≤ T ≤ T_max
||w_mean|| + ||A|| ≤ w_max
d_min ≤ d ≤ d_max
d ≤ visibilidade
permitted = ¬enabled ∨ C
```

`C_precip` exige taxa de precipitação dentro do limite e neve permitida quando declarada. `C_target` exige que o primeiro sólido na mira seja a parede selecionada. `C_path` exige que a balística alcance essa parede antes de chão/obstáculo/timeout/falha numérica. `C_surface` exige espaço para os semieixos da abertura. Distância e visibilidade também são verificadas para a posição de impacto prevista, além da distância do raio.

As faixas padrão do perfil fornecido são `0,25..30 m`, `−10..45 °C`, vento limitado por `15 m/s`, precipitação até `10 mm/h` e neve não permitida. Esses números são **decisões provisórias de projeto**, sem comprovação experimental ou certificação. Não representam um alcance físico calculado: mesmo dentro da faixa, a trajetória pode falhar.

O motor verifica a regra no acionamento e novamente no instante de lançamento. Isso evita consumir uma dose quando a fase da rajada, depois da carga, produz uma trajetória rejeitada. Uma rejeição inicial mantém estado, energia e volume; uma rejeição após a carga mantém a energia carregada e retorna a `IDLE`, sem custo de disparo ou consumo de dose.

Exemplo: alvo a 4 m com visibilidade de 2 m falha em `C_visibility`. Um sólido a 2 m na frente da parede a 4 m falha em `C_target`. O limite de vento para média de 8 m/s mais amplitude de 12 m/s é 20 m/s e ultrapassa o padrão de 15 m/s, independentemente da fase instantânea.

O perfil principal ativa o envelope; configurações antigas sem `[firing]` preservam `enabled=false`. Com o envelope desligado, `conditions_met` e `reasons` continuam informativos em `conditions`, mas `permitted=true`; colisões e meteorologia física continuam ativas. Código: [firing.rs](../../../crates/portal-core/src/firing.rs), [simulation.rs](../../../crates/portal-core/src/simulation.rs) e [testes](../../../crates/portal-core/tests/adverse.rs). Veja [manual](../../ambiente-e-disparo.md) para a sequência completa e os limites do modelo.
