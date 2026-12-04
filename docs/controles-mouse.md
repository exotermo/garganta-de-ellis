# Movimento com mouse no desktop — 0.7.2

```bash
bash scripts/run.sh desktop --config config/network/traversal.toml --mouse-controls --backend vulkan
```

Feche a janela antiga antes de iniciar o novo modo. `--mouse-controls` ativa o personagem e mantém a cena inteira em formato horizontal. O cursor fica livre, usando posição absoluta da janela; não é necessário capturá-lo nem depender de eventos de movimento relativo. O modo de botões para celular continua disponível separadamente com `--touch-controls`.

| Gesto | Ação |
|---|---|
| Segurar botão esquerdo | Caminhar para a frente enquanto estiver pressionado |
| Soltar botão esquerdo | Parar imediatamente o movimento horizontal |
| Segurar direito e arrastar | Girar/inclinar a câmera |
| Segurar esquerdo e direito, arrastando | Caminhar enquanto orienta a direção do olhar |
| Roda para cima / baixo | Pequeno avanço / recuo, conforme o sinal de rolagem informado pelo sistema |
| Clique da roda, botão do meio | Carregar e disparar o emissor fixo |
| Esc | Parar o movimento e cancelar o arrasto; a janela pode ser fechada pelo X |

Para atravessar: clique a roda, aguarde `STABLE`, mantenha o esquerdo pressionado e oriente com o direito. Se o cursor chegar à borda durante o arrasto, solte o direito, reposicione o cursor e arraste novamente. As colisões e a verificação do corpo inteiro continuam ativas. Não é um modo de voo livre ou de teleportar até um ponto clicado.

WASD, Shift, Ctrl, Espaço, Enter, C, Tab, P e R continuam disponíveis para movimento, corrida, agachamento, salto, disparo, fechamento, destino, pausa e reinício. Neste modo, o clique esquerdo fica reservado à caminhada; disparar usa o meio ou Enter. A posição e a mira do dispositivo continuam fixas na configuração.

Sair da imagem, perder foco, redimensionar, minimizar, suspender, pausar, reiniciar ou pressionar Esc limpa os estados do mouse. Assim, soltar o botão fora da janela não deixa caminhada ou arrasto ativos. Parar o movimento horizontal não interrompe a gravidade ou um salto em andamento.

## Implementação e limites

[mouse_navigation.rs](../crates/portal-desktop/src/mouse_navigation.rs) guarda os botões pressionados e o deslocamento pendente da roda. [main.rs](../crates/portal-desktop/src/main.rs) usa `CursorMoved`, `MouseInput` e `MouseWheel` de winit 0.30.13, conferidos no código instalado. A posição absoluta é convertida pela mesma transformação da janela para a imagem usada no painel mobile; faixas vazias não recebem comandos de navegação.

O arrasto usa coordenadas normalizadas: um deslocamento horizontal equivalente à largura completa corresponde a 360°, e a altura completa corresponde a 180° na inclinação. O personagem mantém seu limite de pitch. Recomeçar o arrasto estabelece uma nova âncora, evitando um salto de orientação ao reposicionar o ponteiro.

A roda solicita 0,2 s de caminhada por unidade de linha, com acúmulo máximo de 1 s em cada direção; o passo fixo limita a quantização a um tick. Deltas em pixels são convertidos a linhas por `pixels/100`, uma escolha de sensibilidade de interface. Durante caminhada com o esquerdo, a roda é ignorada. Ao soltar o esquerdo não fica movimento antigo da roda pendente.

O controle não altera balística, energia do dispositivo, volume de fluido ou geometria dos portais. Não houve mudança de shader ou do layout da GPU. O HUD mostra os gestos do mouse no rodapé. O replay mantém a verificação de versão exata, agora 0.7.2.

## Verificação

Os quatro testes novos verificam pressão/soltura sem disparo acidental, clique do meio, arrasto absoluto sem salto após sair da imagem, limite da roda, limpeza de estado e uma ida e volta real pelo controlador corporal comandada somente por mouse. A transformação entre janela e imagem já tem testes de proporção, HiDPI e margens.

Logs: [formatação, Clippy e testes](pesquisa/mouse/checks.txt), [compilação release](pesquisa/mouse/build.txt). A suíte tem **72 testes automáticos**. A sessão interativa do PC/RDP ainda precisa ser exercitada pelo usuário; os testes de entrada não homologam o cliente remoto específico.

Consulte também o [corpo e a travessia](movimentacao-e-travessia.md) e os [controles do celular](controles-mobile.md).
