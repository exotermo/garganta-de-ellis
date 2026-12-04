# 43 — Orçamento, fases opostas e energia no fluido

**Categoria:** Política energética fictícia e contabilidade. [MathML](equacoes.mml) · [visualizar](../index.xhtml#43-energia-campo).

Energia usa J, potência W, área m², separação d em m e massa da dose m em kg. k_A é J/m², k_d é J/m e k_P é W/m². η∈[0,001;1] é eficiência de transferência. São parâmetros fictícios: não estimam a energia real de formação de um wormhole.

A carga reserva disparo, transferência do campo, abertura, sustentação pelo tempo T e uma margem. O limite legado de carga é mantido como mínimo. O plano é recusado se o alvo exceder a capacidade; fonte líquida positiva já é exigida pelo motor. A carga começa depois da avaliação, sem consumo antecipado da dose.

No disparo, são debitados E_shot+E_g; na abertura, E_opening; em Stable, P por tempo. E_f fica registrado no fluido/campo. Na falha ou no término do fechamento, o valor armazenado passa ao acumulador de calor. O ledger do campo é separado dos outros gastos do dispositivo. Não calcula temperatura ou devolve energia ao reservatório.

Os canais A/B possuem energia positiva, com fases nominalmente opostas. O erro de fase é uma entrada configurada e limitada; o desequilíbrio |2f−1| também é limitado. Não há criação/destruição de energia ou equivalência com energia negativa relativística. e_min e e_ref são controles fictícios em J/kg; e≥e_min permite ativação e o ganho visual satura em 1.

Exemplo independente: E_f=1 MJ e η=0,8 dão E_g=1,25 MJ e perdas de 0,25 MJ. Com f=0,5, cada canal contém 0,5 MJ e o total é 1 MJ. Para m=0,018 kg, e≈55,555556 MJ/kg; com e_ref=100 MJ/kg, gain≈0,555556. Após liberação completa, E_stored=0 e E_released_heat=1 MJ.

Código: [plano e política](../../../crates/portal-core/src/network.rs), [ledger/ciclo](../../../crates/portal-core/src/simulation.rs), [ganho GPU](../../../crates/portal-desktop/src/effects.rs). Testes verificam capacidade, fases, perdas, recusa antes do consumo, carga temporal e liberação no ciclo. Limites físicos estão no [manual](../../navegacao-e-portais.md).

