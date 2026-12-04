# Controles por toque no celular / RDP — 0.7.1

O modo `--touch-controls` permite mover o corpo e operar o dispositivo com botões na imagem. Ele ativa o personagem, abre a janela maximizada e mantém o ponteiro livre, sem captura ou movimento relativo de mouse. A cena ocupa a parte superior da imagem; os botões ficam abaixo, preservando a visão do chão. Um toque ou clique basta; não é necessário manter uma tecla ou botão pressionado.

```bash
bash scripts/run.sh desktop --config config/network/mobile.toml --touch-controls --backend vulkan
```

O perfil [mobile.toml](../config/network/mobile.toml) usa a mesma física e os mesmos destinos do cenário de travessia, com imagem vertical de 640×960. Para manter o formato horizontal, use `config/network/traversal.toml` com a mesma opção `--touch-controls`.

| Botão | Ação |
|---|---|
| DISPARAR | Inicia a carga e o disparo do emissor fixo |
| FRENTE / TRAS / ESQUERDA / DIREITA | Ativa movimento contínuo nessa direção; tocar novamente no mesmo botão interrompe |
| PARAR | Interrompe imediatamente o movimento horizontal e limpa entradas pendentes |
| GIRA ESQ / GIRA DIR | Gira o olhar e a direção de caminhada em 15° por toque |
| OLHA CIMA / OLHA BAIXO | Inclina o olhar em 15° por toque |
| SALTAR | Solicita um salto, quando apoiado e em pé |
| AGACHAR / CORRER | Liga/desliga a postura ou corrida; botão ativo fica destacado |
| DESTINO | Seleciona a próxima âncora, quando o dispositivo está livre |
| FECHAR | Cancela a carga/disparo ou fecha o portal |
| PAUSA / SEGUIR | Pausa/retoma; limpa o movimento ao alternar |

Toque **DISPARAR**, aguarde `STABLE`, depois **FRENTE** para se aproximar e atravessar. Use **PARAR** para parar. Para voltar, gire com GIRA ESQ/DIR e caminhe em direção à outra boca. O painel mantém as restrições de corpo, colisão e espaço livre descritas no [manual de travessia](movimentacao-e-travessia.md).

O comando de movimento continua ativo depois de levantar o dedo, até outra direção, um segundo toque no botão ativo ou PARAR. Perder foco, minimizar, suspender ou pausar limpa os controles e zera a velocidade horizontal. PARAR não congela a queda ou o salto. A câmera gira por botões; toque no cenário não dispara e clique direito não captura o cursor nesse modo.

## Implementação e verificação

O caminho para clientes remotos recebe posição absoluta do ponteiro e clique. O aplicativo usa `CursorMoved` + `MouseInput`, e também aceita `WindowEvent::Touch` nativo. Os campos de posição física foram conferidos no código instalado de winit 0.30.13. Uma proteção evita ativar duas vezes quando um toque também gera clique de mouse, independentemente da ordem desses eventos.

O painel e o teste de clique compartilham a mesma geometria em [touch.rs](../crates/portal-render/src/touch.rs). Coordenadas da janela são convertidas para a imagem usando o viewport centralizado do apresentador; faixas vazias não ativam botões. Os testes exercitam formatos vertical/horizontal, redimensionamento e coordenadas físicas em HiDPI. [controls.rs](../crates/portal-desktop/src/controls.rs) guarda a direção ativada por toque e oferece fallback de tecla lógica quando o evento não informa o código físico. Isso corrige um caminho antes ignorado; a causa específica do problema na sessão RDP não foi medida.

A projeção da cena e das partículas utiliza 48% da altura no modo de toque; os uniformes reutilizam um campo reservado, sem novo buffer ou mudança da física.

Verificações desta entrega: [formatação, Clippy e testes](pesquisa/mobile/checks.txt), [build release](pesquisa/mobile/build.txt) e [demonstração GPU vertical com painel](pesquisa/mobile/gpu-report.json). O roteiro sem janela verifica renderização e ida/volta; os testes de entrada verificam cliques e estados. A sessão real do celular/RDP ainda precisa ser exercitada pelo usuário.

![Painel clicável em formato vertical](imagens/controles-mobile.png)

Para reproduzir a demonstração sem abrir janela, escolha uma pasta nova:

```bash
bash scripts/run.sh desktop --walk-demo --touch-controls \
  --config config/network/mobile.toml --backend vulkan --fallback \
  --no-optics --output output/gpu/mobile-demo
```

`--fallback` solicita Vulkan por software para diagnóstico. Não é necessário para usar os botões. O núcleo físico e as 46 famílias MathML permanecem iguais; esta atualização muda entrada e interface.

A conferência de replay mantém a exigência de versão exata do motor; para gravar novos manifestos desta atualização, execute o cenário em 0.7.1.
