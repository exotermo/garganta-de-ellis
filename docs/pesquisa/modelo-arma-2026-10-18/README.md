# Modelo 3D da arma — 2026-10-18 (versão 0.8.1)

## Pedido

"Faz um modelo 3D da arma, com empunhadura de arma, um design mais quadrado, e o mapa CLI num display na parte superior."

Interpretação adotada: o "mapa CLI" é a tela de 300×300 que a CLI gera com `aim --display`. A mesma imagem passa a aparecer numa tela física do modelo, no topo da arma.

## Entregue

| Área | Arquivos | Conteúdo |
|---|---|---|
| Geometria | `crates/portal-desktop/src/scene.wgsl` | `device_hit`: cano quadrado, anel da boca, câmara de carga entre placas, corpo, trilho inferior, empunhadura inclinada 15° com tampa do CO₂, guarda-mato, gatilho e carcaça da tela inclinada 32°. São caixas orientadas, com referencial que depende só do cano e da vertical do mundo |
| Materiais | `crates/portal-desktop/src/composite.wgsl` | Polímero (7) e tela (8). A câmara (4) usa coordenadas da caixa. `screen_color` amostra a textura com nível de mip calculado pela área do pixel |
| Textura | `crates/portal-desktop/src/effects.rs`, `gpu.rs`, `main.rs` | Textura `display_px` com mipmaps 2×2 gerados na CPU. É enviada a cada quadro só se a imagem mudou. Binding 4 da composição, amostrador no 5. Uniforme `device` (26+64 vetores) |
| Inspeção | `effects.rs` (`inspection_camera`), `main.rs`, `controls.rs` | Tecla `I`: câmera por trás e à esquerda, acima, que mostra a arma inteira. A mira continua saindo dos olhos |
| Pegada | `crates/portal-core/src/handheld.rs`, `config/handheld/co2.toml` | Padrão `(0,10; −0,14; 0,62)` m, para a tela superior caber na visão em primeira pessoa |
| Matemática | [família 49](../../matematica/49-dispositivo-mao/README.md#modelo-3d-e-tela-superior-081-só-visual) e [visualizador](../../matematica/index.xhtml#49-dispositivo-mao) | Três linhas novas: referencial da arma, eixos e UV da tela, área do pixel e nível de mip, com exemplo |
| Manual | [dispositivo-mao.md](../../dispositivo-mao.md#modelo-3d-081) | Peças e medidas, tecla `I` e limites |

O núcleo físico não mudou, exceto o valor padrão da pegada. O teste de pose foi atualizado para o novo bocal `(0,10; 1,48; 0,62)`. O CLI `aim` usa `--from` explícito e não depende da pegada.

## Escolhas durante a implementação

- **Pegada.** Com a pegada antiga, a arma ficava quase toda fora do quadro, na borda direita. Foram testadas três posições, renderizadas em 960×640. Em `(0,09; −0,17; 0,60)` e `(0,10; −0,21; 0,68)` a tela ficava cortada na borda de baixo. Em `(0,10; −0,14; 0,62)` a tela aparece inteira, com o corpo embaixo e a câmara ao lado.
- **Referencial independente da câmera.** A primeira versão usava o "up" da câmera, que mudaria a arma na câmera de inspeção. Passou a usar a vertical do mundo.
- **Mip sem derivadas.** A tela é amostrada dentro de ramos por material. O nível vem da distância, do campo de visão e da inclinação, em vez de `textureSample` com derivadas implícitas.
- **Empunhadura fora da primeira pessoa.** A arma segue a câmera, então a empunhadura fica abaixo do campo de visão em qualquer direção do olhar. A câmera `I` é o meio de ver o modelo inteiro.

## Verificações nesta máquina

- [Checagem completa](checagem.txt): `bash scripts/check.sh --offline` — formatação, Clippy com avisos como erros e **87 testes automáticos** passaram; os 6 gráficos ficaram ignorados.
- [Suíte gráfica](gpu.txt): os **6 testes gráficos** passaram com `--ignored --test-threads=1` em Vulkan por software (llvmpipe). O teste do aparelho agora também exige:
  - pixels da tela superior que só mudam depois do envio da imagem;
  - o modelo ocupando mais de 1/8 do quadro na câmera de inspeção.
- Quadros do teste, em 320×240 ([registro](gpu-quadros.txt)):
  - [mão](device-hand.png);
  - [mão sem imagem na tela](device-hand-dark.png);
  - [inspeção](device-inspect.png);
  - [emissor fixo](device-fixed.png).
- Quadros em 960×640: [primeira pessoa](960x640/device-hand.png) e [inspeção](960x640/device-inspect.png), com [registro](960x640/execucao.txt). Foram feitos com uma variante temporária do mesmo teste, com a resolução trocada por `sed` e depois revertida. O `md5` do `gpu.rs` restaurado é igual ao da cópia de antes.
- [Build release](build.txt): `portal-desktop` e `portal-cli` com `--locked --offline`, versão 0.8.1, sem mudança de dependências.
- [Verificador documental desta entrega](verify-docs.py), [resultado](docs-verification.json):
  - 49 famílias, MathML igual ao visualizador;
  - links locais;
  - 84 exemplos aritméticos, incluindo os 7 novos;
  - grava apenas nesta pasta.

Testes por software, sem janela. Não houve teste na Radeon, medição de FPS ou sessão RDP.

## Incidente com registro histórico

Durante a edição da família 49, o verificador da 0.8.0 (`../dispositivo-mao-2026-10-18/verify-docs.py`) foi rodado por engano e sobrescreveu `../dispositivo-mao-2026-10-18/docs-verification.json`. Não havia cópia do arquivo.

O arquivo foi regerado pelo mesmo script, sem mudanças, sobre o estado documental da 0.8.0, reconstruído numa cópia temporária. Nessa cópia foram desfeitas as três edições desta entrega: pose da família 49, pegada do manual e linhas novas da MathML. O resultado tem 326 linhas de equação, 1155 links, 77 exemplos e `errors: []`.

O script é determinístico, mas não há como provar identidade byte a byte com o original.

## Pendências

- Abrir `bash scripts/run.sh desktop --config config/handheld/co2.toml --mouse-controls --backend vulkan`. Conferir a arma, a tela no topo, a câmera `I`, a cópia `H`, o disparo e a travessia na janela real.
- Ficam para depois: mão e braço, animação de recuo, sombra real da arma, colisão do modelo e versão no renderizador da CPU.
