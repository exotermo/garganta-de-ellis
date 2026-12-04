# ADR 0005 — Superfície e efeitos GPU por rasterização

Estado: implementada em 0.4.0. Data: 2026-10-16.

O usuário pediu prioridade à renderização GPU, abertura visual do portal, disparo realista e sensação de líquido com energia em conflito. O apresentador anterior recebia uma imagem final da CPU, portanto não transferia esse trabalho gráfico para a GPU.

Decidimos manter o solver PBF CPU por tick e enviar instâncias de partículas ao wgpu. Profundidade esférica, espessura, filtro bilateral, normais, material, geometria procedural, portal e composição HDR/bloom usam passes raster WGSL. A referência CPU e o núcleo calibrável permanecem independentes. Isso implementa o caminho gráfico sem exigir compute ou introduzir dois solvers com comportamento diferente.

Profundidade e ping-pong usam RGBA32Float com `textureLoad` e layouts não filtrantes; espessura/HDR/bloom usam RGBA16Float. A precisão de 16 bits na profundidade perto de 4 m seria comparável ao raio de gotas. Conferimos formatos do adaptador e a saída sRGB; ausência de capacidades é erro explícito. Capturas fazem readback sob demanda, com conversão de canais BGRA para RGBA.

O cache de Ellis continua calculado uma vez na CPU e enviado como atlas. Ondas, advecção e campos opostos de carga são escolhas de arte, sem atribuição a uma dinâmica gravitacional ou eletromagnética. Tempo visual segue o snapshot para congelar em pausa e permanecer independente da frequência de desenho.

Alternativas: continuar compondo CPU não atende à prioridade GPU; migrar PBF imediatamente para compute ampliaria escopo e exigiria validação adicional do solver; malha volumétrica/marching cubes pode ser considerada para múltiplas interfaces, mas não é necessária para esta superfície frontal. Custos, limites e fontes estão no [manual GPU](../renderizacao-gpu.md) e na [pesquisa](../pesquisa/renderizacao-gpu.md).

Aceite de software: teste gráfico explícito de crescimento, carga, oclusão, pausa e BGRA, sequência exportada e inspeção dos quadros. Desempenho e compatibilidade no aparelho continuam pendentes por decisão do usuário.
