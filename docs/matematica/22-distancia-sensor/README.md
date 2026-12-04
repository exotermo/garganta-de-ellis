# Distância ToF e ponto amostrado

**Categoria:** Princípio ideal e transformação geométrica. **Etapa:** P8. **Módulo Rust proposto:** `platform/sensors`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#22-distancia-sensor) · [Catálogo](../README.md)

## Equações em texto

```text
d=v_prop Δt_roundtrip/2; x_sample=o_sensor+d_sensor r_sensor; ||r_sensor||=1
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| v_prop | m/s | velocidade de propagação no meio |
| Δt_roundtrip | s | tempo total ida/volta ideal |
| d; d_sensor | m | distância ideal/valor já calibrado |
| o_sensor; x_sample | m | origem e ponto no referencial do cenário |
| r_sensor | 1 | direção transformada pela pose do sensor |

## Hipóteses e domínio de validade

Princípio ToF de percurso de ida/volta. Sensores comerciais normalmente já entregam distância processada; não medir nanosegundos por GPIO. Aplicar validade, timestamp e calibração.

## Fundamentação e derivação

Distância percorrida é velocidade×tempo; dividir por dois remove o retorno. Ponto mundial deriva de origem+distância×direção.

## Exemplo de referência

No vácuo, 2 m correspondem a aproximadamente 13,3426 ns de ida/volta. Um sensor pontual continua sem fornecer normal/área da parede.

## Verificação prevista

Conferir transformação extrínseca sensor/bico, validade e atraso. Não tratar amostra ausente como zero metros nem validar plano com um único ponto.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- [ST: exemplo de sensor ToF](https://www.st.com/en/imaging-and-photonics-solutions/vl53l1x.html) — S01.
- [NIST/CODATA: constantes](https://physics.nist.gov/cuu/Constants/Table/allascii.txt) — N01.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
