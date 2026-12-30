# 42 — Transformação entre entrada e saída

**Categoria:** Geometria rígida e identificação escolhida. [MathML](equacoes.mml) · [visualizar](../index.xhtml#42-par-portais).

c_A e c_B são centros em metros; n,r,u são bases unitárias, B e R são matrizes adimensionais. n e up_hint precisam ser finitos e não paralelos. Vetores v podem ser direção de raio ou velocidade em m/s; a transformação preserva sua norma sem normalizar velocidades.

A matriz F gira 180° em torno do eixo vertical local. Com B ortonormal, R é uma rotação e a inversa é obtida trocando as bocas. Isso evita uma reflexão com determinante −1. Um vetor entrando contra a normal de A sai a favor da normal de B.

Exemplo: B_A=B_B=I, c_A=(0;0;0), c_B=(10;0;0). O ponto (1;2;3) passa a (9;2;−3), e o caminho inverso retorna ao original. Um vetor (0;0;−1) passa a (0;0;1).

Identificação geométrica escolhida para o portal plano; não é uma geodésica integrada pela garganta de Ellis. As primitivas não detectam travessia ou colisão automaticamente. A dupla compartilha identificador e abertura e existe apenas durante abertura, estabilidade e fechamento.

Código: [Mouth e PortalPair](../../../crates/portal-core/src/network.rs), [ciclo](../../../crates/portal-core/src/simulation.rs), [visão GPU](../../../crates/portal-desktop/src/mouth.wgsl) (o antigo `network.wgsl`, incorporado em 0.12.0). Testes conferem ida/volta, norma, orientação espacial e ciclo do par. O ambiente remoto mostrado é procedural.

