# 36 — Crescimento, ondas e borda do portal

**Categoria:** aproximação de renderização / composição artística. [MathML](equacoes.mml) · [visualizar](../index.xhtml#36-portal-dinamico).

`A` é `Snapshot.aperture` (0–1), `a,b` são semieixos finais em metros e `q,R,θ` são coordenadas normalizadas; θ usa radianos e t usa segundos. Escalar cada semieixo por `sqrt(A)` faz a área ideal crescer proporcionalmente a A. O smoothstep temporal permanece no núcleo, família [24](../24-temporizadores-animacao/README.md). A máscara não é calculada quando `A≤10⁻⁵`; a borda ondulada é decoração e pode ultrapassar um pouco a elipse testada pelo domínio.

A intensidade `I` é 0,065 em abertura/colapso e 0,018 nos demais estados. O antialias usa `aa=max(fwidth(R),0,001)`. A borda soma rim gaussiano, halo exponencial, uma segunda faixa deslocada e faíscas por fase angular. O interior rotaciona q pelo pequeno ângulo β, amostra o atlas de Ellis com coordenadas limitadas a [0,005;0,995] e soma filamentos procedurais. Essas extensões e suas constantes completas estão em `portal_color`; são composição artística, sem dinâmica de garganta deduzida de Einstein.

O pulso radial usa distância em metros ao impacto e idade em segundos desde entrada em Opening. Propaga visualmente a 2,8 m/s, largura de 0,025 m e decaimento `exp(−9age)`. Fica desativado fora desse estado. Iluminação aproximada sobre sólidos é proporcional a `sqrt(A)/(1+2,5d²)`.

Exemplo: abertura A=0,25 gera semieixos com metade do tamanho e um quarto da área ideal. O limite da ondulação é |w|≤I, pois os pesos somam 1. Em 0,2 s, o pulso está a 0,56 m do impacto e seu decaimento temporal é exp(−1,8).

Código: [composite.wgsl](../../../crates/portal-desktop/src/composite.wgsl), [effects.rs](../../../crates/portal-desktop/src/effects.rs). Teste GPU confere aumento da região alterada com a abertura e repetição em pausa. Não há comprovação física da formação de um portal.

