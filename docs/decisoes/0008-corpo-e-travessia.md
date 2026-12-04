# ADR 0008 — Corpo cinemático e travessia bidirecional

Aceita e implementada em 0.7.0, 2026-10-17.

O par já transformava pontos e raios, mas não havia corpo, movimentação ou câmera que atravessasse. Adotamos uma cápsula humana cinemática no núcleo, independente do dispositivo, com entrada aplicada por passo fixo e pose utilizada pelo renderer. Sua API não altera energia, fluido ou a máquina de estados do dispositivo.

Mantemos um controlador próprio para chão, AABBs e planos finitos já presentes no projeto, sem dependência nova de física. Cápsula versus caixa usa distância segmento–AABB; projeção do corpo versus elipse usa um retângulo conservador. A passagem exige estado estável, duas bocas verticais, espaço na saída e transformação de velocidade e olhar junto com a posição. Não há generalização para corpos articulados, rampas ou portais horizontais nesta decisão.

A GPU consulta o cenário compartilhado através das duas bocas em uma passagem, substituindo a sala procedural desconectada da posição real. Registramos travessias separadamente dos eventos do dispositivo. GUI, captura de mouse e medidas no aparelho continuam dependendo de validação interativa; ensaios de renderização sem janela não as homologam.

Contrato, parâmetros e limitações: [movimentação e travessia](../movimentacao-e-travessia.md). Fontes e justificativa: [pesquisa](../pesquisa/travessia/fontes.md).
