# A Terra no tecido do espaço-tempo — 2026-10-19 (versão 0.9.1)

## Pedido

"Mas você desconsiderou totalmente a própria deformação do planeta no tecido espaço-tempo para essa simulação web e em geral na verdade."

## O que estava faltando, e o que já existia

| Onde | Na 0.9.0 | Na 0.9.1 |
|---|---|---|
| Mapa da página | Só o corpo, a arma, a dose e as gargantas. A Terra, a maior fonte da cena, não aparecia | Camada azul com a curvatura da esfera sob o chão: `1,22×10⁻²⁰` no mapa, ~48 000 vezes o poço do corpo |
| Painel | `Φ/c²` da superfície, `g/c²` e olhos × pés, como números soltos | Poço do planeta do centro a 5 R, com a cena, a ISS e o GPS. Também `r_s=8,87 mm`, rotação, relógio contra o infinito (−22,0 ms/ano), queda da dose, correção pós-newtoniana e queda da luz |
| Relógios | Só contra o chão | Contra o chão e contra o infinito, com Terra e rotação |
| Portal | Bocas num espaço vazio | Bocas em pontos diferentes do poço: `ΔΦ`, deriva entre os relógios e `m·ΔΦ` para o corpo e a dose |
| Simulação em geral | A balística já integrava a gravidade da Terra (`uniform` ou `central`). Isso é o limite newtoniano de `g₀₀`, mas não estava dito nem quantificado | A explicação está na página e na família 50. As correções pós-newtonianas são ~10⁻¹⁰ m num disparo de 4 m, por isso **a trajetória do núcleo não foi alterada** e os replays continuam válidos |

**Pendência real, não implementada:** a travessia transporta o corpo de forma rígida e não cobra `m·ΔΦ` entre bocas em potenciais diferentes. A página só calcula esse valor.

## Entregue

| Área | Arquivos | Conteúdo |
|---|---|---|
| Núcleo | `crates/portal-core/src/spacetime.rs` | `earth_potential` (esfera uniforme com centro em `(0,−R,0)`, o mesmo da balística central), `earth_potential_difference` (forma estável), `rotation_potential`, `Earth` com perfil e marcadores, relógios contra o infinito, `MouthGravity`, canal `earth_potential` na grade |
| Página | `crates/portal-render/src/spacetime.html` | Camada azul, cartão e gráfico da Terra, relógios contra o infinito, bloco "as bocas no poço da Terra" |
| Matemática | [família 50](../../matematica/50-tecido-espaco-tempo/README.md) e [visualizador](../../matematica/index.xhtml#50-tecido-espaco-tempo) | Quatro linhas novas na MathML: `Φ_T` e a diferença estável, rotação e relógio contra o infinito, `ε_PN` e queda da luz, bocas. A seção "A Terra" tem os exemplos, e uma frase errada sobre a Terra nos limites foi corrigida |
| Manual | [tecido-espaco-tempo.md](../../tecido-espaco-tempo.md) | Camada azul, cartão da Terra, leitura e limites |

## Problemas encontrados durante a entrega

- **Cancelamento numérico.** A primeira versão subtraía dois `Φ_T` de ~6×10⁷ J/kg para obter diferenças de 10⁻⁴ J/kg. Os testes acusaram erro relativo de ~2×10⁻⁵. O código passou a usar `GM(r_p²−r_q²)/(r_p r_q (r_p+r_q))`, com `r_p²−r_q²` formado sem `R²`. O teste de 10 m ao longo do chão agora fecha em 10⁻¹¹.
- **Expectativas erradas nos testes, com o código correto.**
  - Os relógios da superfície perdem ~22 **ms** por ano em relação ao infinito, não µs.
  - O fundo da bacia fica sob a origem, não no centro do mapa.

  Os dois testes foram corrigidos para a física certa.
- **Verificador documental herdado.** `check()` usa `abs_tol=1e-12`. Por isso, valores abaixo disso passavam sem serem conferidos, e isso inclui os exemplos da família 50 registrados na [0.9.0](../tecido-espaco-tempo-2026-10-19/README.md). Neste [verificador](verify-docs.py), todas as checagens da família 50 (as 17 da 0.9.0 e as 13 novas) usam `check_rel`, só relativa. Todas passaram. O registro da 0.9.0 não foi alterado.
- **Bocas fora do chão.** O exemplo das bocas de ALPHA precisou usar `r₀=R+y`, porque as bocas estão a 1,249 m de altura. A diferença de 4×10⁻¹² m entre as alturas simuladas limita a fórmula fechada a 10⁻⁶.

## Verificações nesta máquina

- [Checagem completa](checagem.txt): formatação, Clippy e **99 testes automáticos** passaram; os 6 gráficos ficaram ignorados. Os 3 testes novos estão em [spacetime.rs](../../../crates/portal-core/tests/spacetime.rs):
  - limite newtoniano, curvatura do chão e rotação;
  - Terra na página;
  - `ΔΦ` entre as bocas.

  A [primeira execução](checagem-antes-formatacao.txt) falhou só na formatação.
- A suíte gráfica não foi repetida: a entrega não muda shaders nem o desktop. O último resultado é o da [0.9.0](../tecido-espaco-tempo-2026-10-19/gpu.txt).
- [Build release](build.txt): 0.9.1, `--locked --offline`.
- CLI `spacetime` no perfil de travessia, com [saída de erro](cli-stderr.txt):
  - dose em voo: [estado](estado-dose-em-voo.json), [página](pagina-dose-em-voo.html), [captura](arquivo-dose-em-voo.png);
  - par estável: [estado](estado-estavel.json), [página](pagina-estavel.html), [captura](arquivo-estavel.png), [bloco das bocas](painel-bocas-estavel.png).

  As capturas foram feitas no Firefox sem janela.
- [Verificador desta entrega](verify-docs.py), [resultado](docs-verification.json):
  - 50 famílias, MathML igual ao visualizador;
  - links locais;
  - checagens relativas da família 50;
  - grava apenas nesta pasta.

A página ao vivo pelo servidor não foi testada de novo: o servidor e o protocolo não mudaram. Não houve teste com a janela do desktop aberta.
