# Solução analítica sem arrasto

**Categoria:** Referência exata do modelo uniforme. **Etapa:** P3. **Módulo Rust proposto:** `physics/reference`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#07-queda-livre-referencia) · [Catálogo](../README.md)

## Equações em texto

```text
x(t)=x0+v0 t+a_g t²/2; v(t)=v0+a_g t
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| x0; x | m | posição inicial e final |
| v0; v | m/s | velocidade inicial e final |
| a_g | m/s² | aceleração uniforme constante |
| t | s | tempo desde a condição inicial |

## Hipóteses e domínio de validade

Sem arrasto, vento ou colisões; aceleração constante no referencial escolhido.

## Fundamentação e derivação

Integrar dv/dt=a constante e dx/dt=v, aplicando as condições iniciais.

## Exemplo de referência

v0 horizontal de 40 m/s: em 1 s, avanço=40 m e queda=4,903325 m.

## Verificação prevista

Referência de sinais, unidade e contagem temporal para o integrador. Não aplicar após impacto nem comparar com arrasto ligado.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- [Fiedler: integração](https://gafferongames.com/post/integration_basics/) — N08.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
