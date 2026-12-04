# 44 — Cápsula humana, contatos e contenção na abertura

[MathML](equacoes.mml) · [Visualização](../index.xhtml#44-corpo-humano) · [Contrato](../../movimentacao-e-travessia.md)

`f` são os pés (m), `h` a altura (m), `r` o raio (m), `e_y` a vertical unitária. A cápsula é o segmento entre `a=f+r e_y` e `b=f+(h−r)e_y`, somado a uma esfera de raio `r`. Requer `h≥2r`. São dimensões de um avatar, sem distribuição antropométrica presumida.

Para uma caixa, a distância do segmento vertical é separável: `dx=max(min_x−f_x,0,f_x−max_x)` e `dz` análogo. Em Y, `dy=max(min_y−(f_y+h−r),0,f_y+r−max_y)`. Há sobreposição quando `dx²+dy²+dz²<r²−ε_num`, com `ε_num=10⁻¹⁰ m²` para arredondamento. Chão bloqueia se os pés estiverem abaixo dele por mais de `10⁻⁸ m`. Paredes finitas usam extensão projetada `r+(h/2−r)|axis_y|+δ` em cada eixo, com margem `δ=0,002 m`.

Para caber no portal, o centro relativo à boca é `p=f+(h/2)e_y−c`. O segmento central tem semicomprimento `l=h/2−r`; o retângulo projetado tem semiextensões `rx=r+δ+l|right_y|` e `ry=r+δ+l|up_y|`. Basta verificar o pior canto: `((|p·right|+rx)/a_e)²+((|p·up|+ry)/b_e)²≤1`, com semieixos `a_e=largura/2`, `b_e=altura/2`. Todos os outros pontos do retângulo têm menores coordenadas absolutas, por isso essa condição contém a projeção inteira. É suficiente, mas não necessária: o canto do retângulo pode ficar fora enquanto a cápsula ainda caberia.

Exemplo: corpo de 1,75 m e raio 0,22 m, pés no chão, boca centrada em 1,24939212427 m, portal de 1,40 × 2,80 m. O pior canto dá aproximadamente `0,89955<1` e cabe. Com 0,90 × 1,90 m, o resultado é maior que 1 e a passagem é rejeitada. Para uma caixa começando em `z=0,5 m`, cápsula centrada em `z=0,20 m` tem separação 0,30 m e não colide; em `z=0,30 m`, tem separação 0,20 m e colide.

Código: [player.rs](../../../crates/portal-core/src/player.rs), `static_blocked`, `body_fits` e `Plane::overlaps`. Verificação: contato com caixa de 1 mm em passo de 0,05 s, teto ao levantar, corpo estreito e saída obstruída em [testes](../../../crates/portal-core/tests/player.rs). O subpasso limitado não constitui prova de CCD geral.
