# Geodésicas nulas normalizadas

**Categoria:** Derivação da métrica de Ellis. **Etapa:** P6. **Módulo Rust proposto:** `physics/spacetime`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#15-geodesicas-nulas) · [Catálogo](../README.md)

## Equações em texto

```text
θ=π/2; dℓ/ds=p; dp/ds=ℓL²/(ℓ²+b²)²; dφ/ds=L/(ℓ²+b²); p²+L²/(ℓ²+b²)=1
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| s | m | parâmetro afim espacial normalizado, distinto do intervalo ds² |
| ℓ; b | m | posição radial própria e raio de garganta |
| p | 1 | dℓ/ds; conserva o sinal até um retorno |
| L | m | momento angular por energia normalizada |
| φ | rad | ângulo no plano orbital do raio |

## Hipóteses e domínio de validade

Simetria permite um plano orbital; energia temporal normalizada com c dt/ds=1, para que o comprimento espacial por s seja 1. Exigir |L|≤r(ℓ0) nas condições iniciais. Traçar no sentido escolhido da câmera para o céu. L é assinado.

## Fundamentação e derivação

No plano equatorial, lagrangiano espacial (ℓ_dot²+r²φ_dot²)/2. φ cíclica fornece L=r²φ_dot; Euler–Lagrange dá ℓ_ddot=r r_prime φ_dot²=ℓL²/r⁴. A condição nula com energia normalizada fornece p²+L²/r²=1. Substituir r²=ℓ²+b². A derivada da restrição C=p²+L²/r² é 2p·ℓL²/r⁴−2ℓpL²/r⁴=0, verificando sua conservação no sistema contínuo. A dedução e o uso numérico são desta especificação.

## Exemplo de referência

L=0 e p=-1 dão ℓ(s)=ℓ0−s e φ constante. Para raio dirigido à garganta, |L|<b transmite; |L|>b tem retorno; igualdade é crítica.

## Verificação prevista

Residual da restrição, conservação de L, casos radiais e simetria. Raios críticos podem não terminar dentro do limite de passos.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- [James et al.: geometrias e óptica](https://arxiv.org/html/1502.03809v1) — N07.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
