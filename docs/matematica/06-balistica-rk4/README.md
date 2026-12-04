# Integração acoplada por RK4

**Categoria:** Método numérico explícito. **Etapa:** P3. **Módulo Rust proposto:** `physics/integrators`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#06-balistica-rk4) · [Catálogo](../README.md)

## Equações em texto

```text
y=(x,v); y'=f(t,y)=(v,a); k1=f(tn,yn); k2=f(tn+h/2,yn+hk1/2); k3=f(tn+h/2,yn+hk2/2); k4=f(tn+h,yn+hk3); yn+1=yn+h(k1+2k2+2k3+k4)/6
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| x; v | m; m/s | posição e velocidade vetoriais |
| y | estado misto | pares de componentes com unidades distintas |
| f; k_i | derivada do estado | cada componente possui a unidade da respectiva derivada |
| h; t_n | s | passo positivo e tempo do estado |
| a | m/s² | reavaliada nos quatro estados intermediários |

## Hipóteses e domínio de validade

Derivada suficientemente regular no intervalo. Passo fixo não garante estabilidade; colisões e transições são eventos separados.

## Fundamentação e derivação

Quatro avaliações de derivada e combinação com pesos 1,2,2,1. Implementar em componentes coerentes; não somar posição com velocidade diretamente.

## Exemplo de referência

Sem arrasto e com aceleração constante, um passo de 1 s a partir de repouso gera Δy=-4,903325 m e v_y=-9,80665 m/s.

## Verificação prevista

Comparar solução analítica e passos h/h2/h4; conferir que força/posição são recalculadas nos estágios, não só no início.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- [Fiedler: integração](https://gafferongames.com/post/integration_basics/) — N08.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
