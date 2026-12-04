# ADR 0006 — Campo compacto para a fenda visual

Estado: implementada em 0.5.0. Data: 2026-10-16.

O usuário pediu uma equação para distorcer a realidade e criar uma fenda no espaço-tempo. A óptica estática de Ellis existente atua no interior do portal; não deforma a cena externa nem descreve formação física de uma abertura.

Escolhemos um potencial regularizado de suporte compacto no plano da parede, com gradiente analítico e uma referência `f64` testável. O compositor GPU reconsulta a geometria no raio desviado. Mantém o raio original para sólidos à frente e fora do campo. Isso preserva HUD e partículas sem adicionar uma distorção global à imagem final.

A máscara começa estreita e alarga com a abertura; profundidade e franjas são artísticas. O efeito é configurável e independente de balística, consumo, colisões e parâmetros calibrados. A opção `enabled=false` restaura o compositor anterior; a CLI CPU continua sendo referência sem esse efeito.

Não implementamos um solver dinâmico das equações de Einstein. Adotar uma métrica temporal arbitrária ou um tensor de energia inventado implicaria alegações físicas que o modelo não suporta. As geodésicas de Ellis continuam sendo a referência óptica separada. O [manual](../fenda-espaco-tempo.md) define equações, controles e limites, e as [fontes](../pesquisa/fenda/fontes.md) delimitam sua aplicação.

Verificação: derivadas por diferenças finitas independentes, centro/suporte finitos, deslocamento limitado, abertura monotônica e testes gráficos de deformação fora da máscara, primeiro plano e pausa. Contextos de GPU dos testes são serializados após falha nativa observada no llvmpipe quando compilados juntos. Isso não muda o loop de produção, que já usa um dispositivo.
