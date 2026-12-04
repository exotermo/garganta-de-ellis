# 37 — Fluxos opostos e interferência visual na carga

**Categoria:** aproximação de renderização / composição artística. [MathML](equacoes.mml) · [visualizar](../index.xhtml#37-carga-conflito).

`c` é fração de energia relativa ao limiar somente durante Charging; em outros estados é zero. `t` usa segundos simulados módulo 4096. `q` é posição local na esfera visual, dividida pelo raio de 0,13 m; `θ` e z vêm de uma base ortogonal à mira. `speed` é um coeficiente de fase em rad/s; θ usa radianos e z é adimensional. P e N são faixas em sentidos opostos. O produto cria pontos claros de encontro. Não há carga elétrica calculada nem realimentação no domínio.

As cores lineares são ciano (0,05;1;0,8), violeta (0,6;0,08;1) e crista (2,5;2;1,5). O preenchimento vem de `fluid_ml/capsule_ml`, limitado a [0,1]; a fronteira lisa evita um corte duro. A escala visual da esfera é ilustrativa e não conserva o volume físico do reservatório.

`noise` é ruído de valor trilinear com interpolante `s=f²(3−2f)`. Vértices usam `fract(sin(p·(127,1;311,7;74,7))·43758,5453)`. O fbm soma três frequências com pesos normalizados. A amostra da câmara usa `p=(4q_x+0,7t;5q_y−0,9t;4q_z)`. Detalhes de reflexão e base de vidro ficam em `charge_color`; são aproximações de iluminação.

Exemplo: c=0,5 dá speed=6,5 e fator emissivo 1,58. Como P,N∈[0,1], o conflito também está nesse intervalo e só aparece onde ambos os campos se sobrepõem. Pausar não altera fases porque o tempo vem do snapshot.

Código: [composite.wgsl](../../../crates/portal-desktop/src/composite.wgsl), [scene.wgsl](../../../crates/portal-desktop/src/scene.wgsl). O teste GPU compara duas cargas e repete o mesmo estado para conferir congelamento.

