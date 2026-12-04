# Fontes verificadas — corpo e travessia

Revisão de 2026-10-17. As escolhas antropométricas são parâmetros do projeto; nenhuma fonte abaixo é apresentada como validação de um corpo humano atravessando um wormhole.

| Fonte primária | Informação conferida | Aplicação e limite |
|---|---|---|
| [winit 0.30.13 — Window::set_cursor_grab](https://docs.rs/winit/0.30.13/winit/window/struct.Window.html#method.set_cursor_grab) | Modos de captura dependem da plataforma e podem falhar | Tenta Locked e depois Confined; mantém setas como alternativa e libera no foco perdido |
| [winit 0.30.13 — DeviceEvent](https://docs.rs/winit/0.30.13/winit/event/enum.DeviceEvent.html) | MouseMotion contém movimento relativo de dispositivo | Usado apenas quando a janela tem o cursor capturado; pausa suspende o olhar pelo mouse |
| [Rapier — Character controller](https://rapier.rs/docs/user_guides/templates/character_controller/) | Controlador cinemático resolve movimento desejado contra obstáculos; cápsula é uma forma usual para personagens | Referência de arquitetura, sem importar Rapier nem afirmar equivalência com seu solver |
| [Código de referência local: winit 0.30.13](../../../Cargo.lock) | Versão instalada e assinaturas dos eventos/captura verificadas no cache Cargo | Compilação, Clippy e teste de entrada conferem o uso da API; interação real na janela permanece pendente |

Geometria de contato e contenção foram derivadas diretamente para cápsula vertical, AABBs, planos e elipse, com exemplos em [44](../../matematica/44-corpo-humano/README.md). A transformação rígida já existente foi aplicada ao corpo e à velocidade em [46](../../matematica/46-travessia-corporal/README.md). Normas antropométricas, biomecânica, efeitos gravitacionais sobre tecido humano e equivalência de energia potencial entre bocas não são modelos implementados.
