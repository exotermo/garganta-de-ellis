# 39 — Potencial compacto e desvio visual dos raios

**Categoria:** aproximação de renderização / composição artística. [MathML](equacoes.mml) · [visualizar](../index.xhtml#39-campo-distorcao).

`q` usa coordenadas da parede divididas pelos semieixos finais e por `sqrt(A)`; r, R, ε, κ e ψ são adimensionais. A é abertura do núcleo em [0,1]. `τ=twist`, `ρ=ripple`, t é tempo simulado em segundos módulo 4096 e `Jq=(−q_y,q_x)` gira o vetor 90 graus. Os coeficientes de fase têm unidades compatíveis com radianos.

Derivação: aplicar a regra do produto a `ψ=(k/2)ln(1+r²/ε²)(1−r²/R²)³`, com `∇r²=2q`, produz o gradiente exibido. Fora de r<R, o potencial e o deslocamento são zero. O núcleo ε>0 regulariza o centro; a janela cúbica faz potencial e gradiente tenderem a zero no suporte. O limitador atua sobre o deslocamento total, não redefine o gradiente de ψ.

Os termos de movimento são adições artísticas e não são, em geral, gradientes desse potencial. O limite ||δ||≤0,45 é visual. Desativar o efeito ou fechar A≤10⁻⁵ produz identidade; entradas não finitas da referência CPU também retornam identidade. A configuração deve estar validada.

O shader cruza o plano da fenda e converte q+δ de volta a um ponto no mundo. O novo raio aponta da origem para esse ponto. Se o primeiro sólido estiver antes do plano, ou se o desvio introduzir um sólido à frente, mantém o raio original. Não altera a geometria/colisão ou os raios usados na espessura das partículas.

Para um par conectado, a composição GPU protege a perspectiva no interior: `S(q)` é `rupture_coordinates(q)`, definida na família [40](../40-abertura-fenda/README.md), e `g=min(‖S(q)‖,‖S(q+δ)‖)`. Com `N=1` quando há par, o indicador `χ` vale 1 se `N=0` ou `g>1,1`; nos demais casos vale 0. A amostra efetiva é `q_sample=q+χδ`. Todas essas quantidades são adimensionais. O limite 1,1 é uma margem visual que cobre a ondulação máxima de 0,065 da borda. Conferir tanto o ponto original quanto o candidato impede que um raio externo deformado mostre outra cópia da saída. A referência Rust `sample` continua calculando δ; essa seleção da amostra pertence somente à composição da cena no shader.

Essa regra preserva a transformação rígida da família [42](../42-par-portais/README.md) dentro da abertura, nas duas bocas e nas duas faces. O potencial pode dobrar coordenadas fora da abertura; aplicar essas dobras também à passagem produzia regiões invertidas e uma perspectiva diferente da travessia corporal. Borda, brilho e modulação de cor continuam artísticos.

Exemplo: κ=0,2, A=1, ε=0,5, R=2 e q=(1;0) dão w=0,75, ψ=0,06789816193 e ∂ψ/∂q_x=−0,06829632386. Sem movimento, o deslocamento é (+0,06829632386;0). No centro e no suporte r=R, o deslocamento é zero.

Nesse exemplo, com abertura completa `S(q)=q` e par conectado, `g=min(1;1,06829632386)=1`: o indicador é zero e a amostra fica em `(1;0)`. Sem par, o indicador é 1 e permanece a amostra anterior `(1,06829632386;0)`. Isso modifica a aplicação do efeito visual, sem mudar o campo calculado ou o controlador corporal.

Desde a versão 0.7.3 a aplicação também é unilateral: o deslocamento só é usado quando `d·n<0`, isto é, quando o raio da câmera atinge a frente da boca. Pelo verso o raio segue reto e a composição (`composite.wgsl`) mostra a parede comum, sem garganta, distorção ou imagem do destino. A mesma regra do controlador corporal ([46](../46-travessia-corporal/README.md)) fecha a passagem pelo verso.

**Categoria física:** potencial de uma tela de fase artística. Não é uma solução de Einstein ou a fórmula de deflexão de Ellis. A óptica estática já implementada permanece nas famílias [14](../14-metrica-ellis/README.md) e [15](../15-geodesicas-nulas/README.md).

Código: [referência Rust](../../../crates/portal-render/src/rift.rs), [WGSL](../../../crates/portal-desktop/src/rift.wgsl). Testes: [gradiente por diferenças finitas, suporte e limite](../../../crates/portal-render/tests/rift.rs). Ver [manual e fontes](../../fenda-espaco-tempo.md).

