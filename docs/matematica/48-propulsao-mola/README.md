# 48 — Propulsão por mola e pistão (estilo airsoft)

[MathML](equacoes.mml) · [Visualização](../index.xhtml#48-propulsao-mola) · [Contrato](../../dispositivo-mao.md)

O usuário arma uma mola de constante `k` (N/m), comprimindo-a por `x` (m). Ao soltar, o pistão empurra a dose. Só uma fração `η` da energia elástica chega à dose como energia cinética.

## Modelo

- Energia armazenada: `E_s=k x²/2` (lei de Hooke, mola linear).
- Energia cinética da dose: `E_k=η E_s`. A perda `(1−η)E_s` vai para o atrito do pistão, a compressão do ar, a massa da mola e a vibração. O modelo não distingue essas parcelas.
- Velocidade: `v=√(2 η E_s/m_d)`.
- Recuo: `J=m_d v` e `v_r=J/M`, com o mesmo significado da [família 47](../47-propulsao-co2/README.md).
- O trabalho de armar a mola a cada disparo é `E_s`. Não há gás consumido, então a autonomia depende só do fluido.

## Hipóteses e limites

- Mola linear, sem pré-carga, fadiga ou dependência da temperatura.
- `η` é um parâmetro de projeto, não uma medida. Airsofts de mola transferem para uma BB de 0,2 g da ordem de 1 J. Uma dose de 18 g a 40 m/s exige 14,4 J, cerca de 14 vezes isso. A mola do perfil é deliberadamente forte e serve para comparação com o CO₂, não como peça comercial.

## Exemplo

Perfil [spring.toml](../../../config/handheld/spring.toml): `k=9000 N/m`, `x=0,08 m`, `η=0,5`, `m_d=0,018 kg` e `M=1,2 kg`.

- Energia armazenada: `E_s=0,5·9000·0,0064=28,8 J`.
- Energia cinética: `E_k=14,4 J`.
- Velocidade: `v=√(2·14,4/0,018)=40 m/s`, igual à velocidade fixa histórica.
- Recuo: `J=0,72 N·s` e `v_r=0,6 m/s`.

## Código e testes

Código: [propulsion.rs](../../../crates/portal-core/src/propulsion.rs), ramo `PropulsionKind::Spring` de `plan_shot`. Teste em [handheld.rs](../../../crates/portal-core/tests/handheld.rs): energia, velocidade e recuo.
