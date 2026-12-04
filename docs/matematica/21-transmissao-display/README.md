# Transmissão e armazenamento de quadros

**Categoria:** Orçamento de comunicação. **Etapa:** P8. **Módulo Rust proposto:** `platform/display`.

[Equações MathML](equacoes.mml) · [Visualização](../index.xhtml#21-transmissao-display) · [Catálogo](../README.md)

## Equações em texto

```text
B_frame=WH b_pixel/8; R_payload=B_frame f; t_UART≥10 B_frame/baud; t_bus≥8 B_frame/f_bus; B_seq=B_frame f T
```

## Símbolos e unidades

| Símbolo | Unidade | Significado |
|---|---|---|
| b_pixel | bits/pixel | formato de pixels |
| B_frame; B_sequence | bytes | quadro e sequência sem compressão |
| f | quadros/s | taxa de atualização |
| baud | símbolos/s | UART binária 8N1, 10 símbolos por byte de payload |
| f_bus | bit/s | taxa útil ideal de barramento binário serial |
| T | s | duração da sequência |

## Hipóteses e domínio de validade

Pixels sem compressão. UART 8N1; barramento serial exemplificado sem pausas/comandos, portanto tempos são limites inferiores. O controlador real ainda é desconhecido.

## Fundamentação e derivação

Somar bits por pixel e overhead por byte; dividir pela taxa do enlace. Derivação própria, não especificação de um display selecionado.

## Exemplo de referência

RGB565 a 320×240: 153600 bytes/frame. A 30 FPS: 4,608 MB/s. UART 115200 8N1: ≥13,33 s/frame. 60 s de quadros: 276480000 bytes.

## Verificação prevista

Confirmar RGB565/RGB888 e ordem de bytes; medir throughput com protocolo real e controlador. Não assumir UART suficiente para vídeo.

O exemplo é uma referência do modelo declarado. Os testes Rust executados estão no [relatório de implementação](../../resultado-implementacao.md); a validação experimental permanece pendente.

## Fontes

- Derivação própria a partir das definições e hipóteses acima; sem alegação de medida experimental.

Convenções gerais e limites em [modelos físicos](../../modelos-fisicos.md); testes em [validação](../../validacao-e-desempenho.md).
