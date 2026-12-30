# 46 — Cruzamento corporal e transporte de velocidade

[MathML](equacoes.mml) · [Visualização](../index.xhtml#46-travessia-corporal) · [Contrato](../../movimentacao-e-travessia.md)

`p0,p1` são os centros corporais antes/depois de uma tentativa, `f0,f1` os pés, `c_A,n_A` o centro e normal da boca de origem. Distâncias assinadas são `d_i=(p_i−c_A)·n_A`. Desde a versão 0.7.3 cada boca é **unilateral**: há candidato apenas se `d0>10⁻¹⁰ m` e `d1≤0`, ou seja, partindo do semiespaço para onde aponta `n_A`. A fração é `τ=d0/(d0−d1)` e os pés na interseção são `f_cross=f0+τ(f1−f0)`. Candidatos fora da abertura não teleportam. Se a cápsula sobrepuser a abertura vindo de `d0≤0` (verso), o movimento é recusado com `back_face` e a abertura funciona como parede sólida; não há teleporte pelo verso.

A passagem usa `R_AB=B_B diag(−1,1,−1) B_Aᵀ`, de [42 — Par de portais](../42-par-portais/README.md). Ao passar, `f_B=c_B+R_AB(f1−c_A)+δ n_B`, com `δ=0,002 m`; como `d0>0`, a chegada fica sempre na frente da boca de destino, de onde a volta pela mesma frente é permitida. Aplicar a transformação ao fim do subpasso preserva seu deslocamento residual. O pequeno afastamento evita disparos duplicados por erro numérico; ele é uma margem escolhida, não a dimensão física de um túnel.

Velocidade e direção do olhar seguem `v_B=R_AB v_A`, `look_B=R_AB look_A`. Como `R_AB` é ortogonal, `‖v_B‖=‖v_A‖`, preservando `K=m‖v‖²/2` no evento. A gravidade e o controle podem alterar essa energia nos ticks vizinhos. Essa afirmação não abrange energia potencial, trabalho sobre o campo, dilatação temporal ou biologia.

Requisitos adicionais são regras lógicas: estado estável, abertura completa, bocas com vertical +Y, separação mínima de quatro raios, contenção corporal dos dois lados e cápsula de chegada livre. O fechamento retira o corpo para um lado livre quando possível; não calcula interação entre tecido humano e uma borda relativística.

Exemplo: entrada `c_A=(0; 1,25; 4) m`, normal −Z; saída `c_B=(0; 1,25; 20) m`, normal +Z; ambas com vertical +Y. A rotação é identidade: vindo da frente (`z<4`), pés em `(0; 0; 4,01)` passam a `(0; 0; 20,012)` incluindo a margem. Vindo de `z>4` a −3 m/s, o corpo para no verso sem evento de travessia. Velocidade `(0; 0; 1,5) m/s` mantém módulo 1,5 e um corpo de 75 kg tem `K=84,375 J` antes e depois. Coordenadas usam vírgula decimal neste exemplo; vetores no código usam ponto decimal.

Código: [Player::try_move](../../../crates/portal-core/src/player.rs) e [shader mouth.wgsl](../../../crates/portal-desktop/src/mouth.wgsl) (o antigo `network.wgsl`, incorporado em 0.12.0). Testes cobrem giro de saída em 90°, retorno imediato pela frente da saída, bloqueio pelo verso das duas bocas, pausa sem duplicação, fechamento e repetição determinística.
