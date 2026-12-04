# Fontes verificadas para a fenda — 0.5.0

Consulta em 2026-10-16, antes da implementação do campo. Não houve instalação de dependências ou mudança de driver.

| Fonte primária | Conteúdo usado | Limite da aplicação |
|---|---|---|
| [LIGO/Caltech — Einstein's theory and gravitational waves](https://dcc.ligo.org/public/0033/G000162/000/G000162-00.pdf) | Relação entre geometria e matéria/energia nas equações de Einstein | Contexto físico; o campo visual novo não resolve essas equações |
| [James et al., Visualizing Interstellar's Wormhole, v1](https://arxiv.org/html/1502.03809v1) | Construção de imagens por métricas, geodésicas e mapeamento dos céus | Fundamenta a separação entre métrica óptica e arte; o projeto já possui Ellis estático, não uma reprodução completa do DNGR |
| [Nakajima e Asada, Deflection angle of light in an Ellis wormhole geometry, v1](https://arxiv.org/abs/1204.3710v1) | Deflexão de luz específica de Ellis | Não fornece o potencial compacto implementado nesta versão |

O potencial logarítmico com janela cúbica, seus limites, o corte estreito e a profundidade aparente são decisões próprias. O gradiente é derivado pela regra do produto e conferido numericamente. Não se atribuem essas fórmulas a uma solução publicada de Einstein. Veja [39](../../matematica/39-campo-distorcao/README.md) e [40](../../matematica/40-abertura-fenda/README.md).

A API é a mesma wgpu 30.0.1 fixada no lockfile. O campo acrescenta somente duas linhas `vec4` ao uniforme e funções WGSL ao compositor. As verificações de formatos existentes continuam vigentes. Não há novos requisitos de compute, filtragem float32 ou instalação de ferramentas no runtime Rust.
