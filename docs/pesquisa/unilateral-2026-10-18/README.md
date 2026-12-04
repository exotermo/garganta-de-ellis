# Bocas unilaterais — 2026-10-18 (versão 0.7.3)

## Decisão

Diante da escolha entre manter visão/passagem pelas duas faces de cada boca ou fechar o verso, o usuário pediu a combinação "B e C": **conexão e travessia apenas pela frente de cada boca**, com o verso mostrando a parede comum; na frente ficam a garganta e a distorção externa. A ida e a volta entre as bocas foram mantidas.

A frente é o semiespaço para onde aponta a normal da boca. Essa é uma regra de projeto do simulador, não uma propriedade física demonstrada de wormholes.

## O que mudou

| Área | Arquivo | Mudança |
|---|---|---|
| Corpo | `crates/portal-core/src/player.rs` | Cruzamento só com `d0>10⁻¹⁰` e `d1≤0`. `gate` recebe a posição anterior ao movimento e recusa com `MovementBlock::BackFace` quando o centro corporal vem do verso; a abertura passa a agir como sólido por esse lado. `collides` virou função associada com a posição de aproximação, para validar a chegada no próprio referencial da saída. |
| Teste do corpo | `crates/portal-core/tests/player.rs` | `portal_back_faces_block_approach_without_teleporting` aproxima pelo verso da entrada e da saída e exige bloqueio sem evento. Os testes existentes de ida/volta e de retorno imediato com a cápsula ainda sobre o plano continuam passando. |
| Distorção | `crates/portal-desktop/src/rift.wgsl` | `rift_at` só desloca raios com `d·n<0` (frente). |
| Composição | `crates/portal-desktop/src/composite.wgsl` | `portal_color` devolve a cor base quando a direção de visão não atinge a frente da boca: sem garganta, borda ou imagem do destino no verso. |
| Teste gráfico | `crates/portal-desktop/src/gpu.rs` | `connected_fronts_preserve_perspective_and_back_faces_stay_opaque` (substitui o teste de perspectiva das quatro vistas): frentes preservam a perspectiva e mantêm a lente; versos são idênticos ao quadro sem efeito e à parede fechada durante abertura, estabilidade e colapso. |
| Versão | `Cargo.toml`, `Cargo.lock` | 0.7.2 → 0.7.3 (somente os pacotes do workspace; dependências inalteradas). |
| Matemática | famílias [46](../../matematica/46-travessia-corporal/README.md) e [39](../../matematica/39-campo-distorcao/README.md), [visualizador](../../matematica/index.xhtml) | Condição de cruzamento unilateral, margem `δ n_B` sem `sign(d0)`, bloqueio pelo verso e aplicação unilateral da distorção. |

## Verificações nesta máquina

- [Regressão do corpo antes](regressao-corpo-antes.txt): com a regra anterior, aproximar pelo verso teleportava (evento `Traversal` no tick 935).
- [Regressão gráfica antes](regressao-gpu-antes.txt): com os shaders anteriores, o verso era deformado pela lente.
- [Corpo depois](corpo.txt): os 9 testes de `tests/player.rs` passaram.
- [Teste gráfico unilateral](gpu-unilateral.txt): passou após as mudanças nos shaders (14 s em llvmpipe). Uma execução anterior interrompida, que ainda estava em andamento, foi substituída por esta.
- [Checagem completa](checagem.txt): `bash scripts/check.sh --offline` — formatação, Clippy com avisos como erros e **74 testes automáticos** passaram; os 5 gráficos ficaram ignorados nessa checagem normal.
- [Suíte gráfica](gpu-todos.txt): os **5 testes gráficos** passaram com `--ignored`, incluindo ida/volta da câmera e orientação da saída.
- [Verificador documental](docs-verification.json) de `travessia` (46 famílias): MathML igual ao visualizador, 302 linhas de equação, links locais e 64 exemplos aritméticos sem erros. Os de `mobile`, `mouse` e `transferencia` também passaram. Os de `gpu`, `fenda` e `rede` ainda esperam 38, 40 e 43 famílias, das versões em que foram gravados, e por isso param na contagem. Não é regressão desta mudança. **Correção posterior:** esses scripts também gravam o resumo em `docs-verification.json` da própria pasta histórica. A execução de `travessia`, `mobile`, `mouse` e `transferencia` sobrescreveu esses quatro registros; eles foram restaurados byte a byte a partir do pacote `portal-sim-v0.7.2.zip`. Verificações novas usam um script próprio, que grava somente na pasta da entrega (ver [dispositivo na mão](../dispositivo-mao-2026-10-18/README.md)).

Os testes gráficos usaram Vulkan por software (llvmpipe), sem janela. Não constituem teste na Radeon, medição de FPS, integração RDP ou homologação física. A validação interativa depende de reabrir o aplicativo no PC:

```bash
bash scripts/run.sh desktop --config config/network/traversal.toml \
  --mouse-controls --backend vulkan
```

## Pendências

- Conferir na janela real: frente das duas bocas com destino e distorção; verso como parede; ida, giro e volta.
- Portais dentro de portais e transporte de partículas/objetos continuam fora do escopo.
