# ADR 0007 — Destino, energia do fluido e par conectado

Estado: implementada em 0.6.0. Data: 2026-10-16.

O mecanismo proposto pelo usuário associa a dose energizada à abertura de um túnel entre uma entrada e um destino escolhido. O aparelho funcionaria como um navegador, planejando energia e coordenando campos opostos.

Implementamos um catálogo opcional com poses e coordenadas WGS84, um par com abertura conjunta e uma transformação rígida reversível entre as bocas. A GPU demonstra uma passagem óptica plana para uma sala procedural. A transformação é definida no domínio em f64 e reaplicada ao raio relativo da GPU, evitando enviar coordenadas geodésicas grandes ao shader.

O orçamento usa coeficientes identificados como fictícios para campo, distância, área e manutenção. O controlador valida âncora/folga, capacidade e limites assumidos de fase antes da carga e da dose. Registra energia positiva por canal, perdas e liberação para calor, sem cancelar parcelas energéticas de sinais opostos. O ganho da distorção depende da energia específica registrada na dose e de uma referência configurável.

A política não fornece uma previsão de criação física de wormholes. GPS sozinho também não confirma a existência/segurança de uma saída. Não há sensor, firmware, energia negativa relativística ou malha de fase medida. A validação física continua distinta da demonstração do fluxo de software.

Compatibilidade: `network.enabled=false` preserva o mecanismo anterior. O schema de configuração permanece 1; Snapshot/eventos ganham campos próprios e a versão 0.6.0 continua usando a conferência de versão do replay. O CSV existente permanece com 20 campos.

Aceite: eixos geodésicos conhecidos, ida/volta rígida, orçamento/perdas, recusa sem consumo, ciclo completo com liberação, replay e visão GPU dependente da orientação da saída. Ver [manual](../navegacao-e-portais.md), [resultados](../resultado-rede.md) e [fontes](../pesquisa/rede/fontes.md).
