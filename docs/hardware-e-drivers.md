# Hardware, sistema e drivers

## Atualização após implementação

A toolchain Rust 1.99.1 foi instalada em `.tools/` e os quatro pacotes foram construídos; os drivers do sistema não foram modificados. O inventário original abaixo documenta a condição anterior à instalação. Evidências atuais de build e diagnóstico estão no [relatório](resultado-implementacao.md). A homologação do Atom continua pendente.

## Evidência observada antes da implementação

O [relatório bruto](pesquisa/ambiente-desenvolvimento.txt) foi produzido por [coletar-ambiente.sh](ferramentas/coletar-ambiente.sh). Ele descreve a máquina acessível ao agente, **não o Atom do prop**. O coletor usa leituras locais, não instala pacotes e não altera configurações.

| Item | Observado |
|---|---|
| SO | Fedora Linux 43, KDE Plasma |
| Kernel | Linux 7.1.4-104.fc43.x86_64 |
| CPU | Intel Core i5-11300H, 8 CPUs lógicas expostas |
| Memória física exposta | 16.140.344 KiB, aproximadamente 15,4 GiB |
| GPU PCI | Intel TigerLake-LP GT2 / Iris Xe, `8086:9a49`; NVIDIA TU117M / GTX 1650 Mobile, `10de:1f9d` |
| Drivers PCI em uso | `i915` e `nvidia`, segundo `lspci -nnk` |
| Pacotes Mesa | `mesa-dri-drivers` e `mesa-vulkan-drivers` 25.3.6-3.fc43 |
| Ferramentas gráficas | `glxinfo`, `eglinfo`, `vulkaninfo` no PATH |
| Rust | `rustc`, `cargo`, `rustup` não encontrados no PATH; isso não exclui instalação fora dele |
| Dispositivos GPU no ambiente do agente | `/dev/dri` não visível, apesar dos dispositivos PCI expostos |
| Teste de renderização | Não realizado; versões efetivas de contexto GL/GLES/Vulkan permanecem pendentes |

Presença de `DISPLAY`/`WAYLAND_DISPLAY`, bibliotecas ou manifestos ICD não demonstra contexto gráfico utilizável. Nenhum teste de FPS foi feito. A GPU do notebook não pode homologar o Atom.

## Alvo declarado e correções

| Característica | x5-Z8300 | x5-Z8350 | Estado |
|---|---|---|---|
| Núcleos | 4 | 4 | Especificação Intel |
| Frequência base | 1,44 GHz | 1,44 GHz | Especificação Intel |
| Burst máximo | 1,84 GHz | 1,92 GHz | Especificação Intel; não frequência sustentada garantida |
| Memória máxima listada | 2 GB | 2 GB | Especificação Intel |
| Tipo listado | DDR3L-RS 1600 | DDR3L-RS 1600 | Corrige a suposição anterior de LPDDR3 |
| Instruções | 64 bits | 64 bits | Não comprova SO/firmware de boot de 64 bits |
| Placa instalada | Desconhecida | Desconhecida | Inspeção necessária |

Fontes: [Intel Z8300](https://www.intel.com/content/www/us/en/products/sku/87383/intel-atom-x5z8300-processor-2m-cache-up-to-1-84-ghz/specifications.html) e [Intel Z8350](https://www.intel.com/content/www/us/en/products/sku/93361/intel-atom-x5z8350-processor-2m-cache-up-to-1-92-ghz/specifications.html).

32 GB eMMC, placa de 10×10 cm, memória soldada e interface do display são requisitos/informações declaradas do projeto, sem confirmação de placa nesta sessão. Nuvem não expande a RAM nem substitui o orçamento do cálculo em tempo real.

## Como homologar o Atom

Executar a partir da raiz do projeto, na sessão local do Atom:

```bash
bash docs/ferramentas/coletar-ambiente.sh
bash docs/ferramentas/coletar-ambiente.sh --graphics
```

Guardar a saída com indicação do aparelho e data; não substituir o relatório do notebook. As consultas opcionais usam timeout e registram falhas. Não inferir suporte a GLES apenas do número de versão do OpenGL desktop.

| Camada | Evidência necessária |
|---|---|
| CPU e SO | Modelo, `uname -m`, `getconf LONG_BIT`, libc e distribuição |
| Boot | Arquitetura UEFI e suporte da placa, se necessário instalar SO; pendente de inspeção |
| Driver de kernel | GPU/PCI e `Kernel driver in use` em `lspci -nnk` |
| OpenGL | Vendor, renderer e versão em `glxinfo -B`, na sessão X11/XWayland disponível |
| EGL/GLES | `eglinfo` e criação de contexto GLES pelo experimento; documentar plataforma EGL usada |
| Vulkan | `vulkaninfo --summary` e posterior consulta dos limites/features do adaptador |
| Aplicação | Janela, textura, resize e sessão sustentada usando os recursos realmente necessários |
| Display | Datasheet, barramento, controlador, formato de pixels e frequência medida |

No Linux, driver do kernel e implementação de APIs em espaço de usuário têm responsabilidades diferentes. `i915` é documentado pelo kernel; não se deve selecionar um driver Mesa ou ICD apenas pelo nome comercial do processador. [Kernel: i915](https://www.kernel.org/doc/html/latest/gpu/i915.html)

A instalação/atualização usará pacotes oficiais da distribuição identificada. Não há comando universal de instalação: versões, nomes, arquitetura e drivers Windows dependem do alvo. Não forçar versão de API por variável de ambiente para fingir compatibilidade.

## Matriz de execução proposta

| Plataforma | Caminho | Condição para aceitar |
|---|---|---|
| Notebook Linux | `winit` + `wgpu`, Vulkan ou GLES | Teste de contexto, superfície e funcionalidades |
| Atom Linux | Mesmo núcleo; backend escolhido por experimento | Drivers e limites reais, benchmark sustentado |
| Atom Windows | Avaliação separada de backend disponível | SO/driver identificados; não transferir resultado do Linux |
| Ambiente sem GPU | CLI, exportação e renderer CPU de referência | Funcionalidade numérica; sem promessa de tempo real |
| ESP32 | Firmware de HUD/eventos ou reprodução | Modelo, RAM/PSRAM, barramento e formato definidos |
| Pi Zero 2 W | HUD/reprodução próprios; renderer CPU limitado a avaliar | Perfil distinto do desktop e benchmark específico |

A documentação do `wgpu` 30 apresenta GL 3.3+ no Windows e GLES 3.0+ no Linux como backends com limitações. A escolha requer consultar `features`, `limits` e `downlevel capabilities`. [Backend](https://docs.rs/wgpu/30.0.0/wgpu/enum.Backend.html), [DownlevelCapabilities](https://docs.rs/wgpu/30.0.0/wgpu/struct.DownlevelCapabilities.html)

O Zero 2 W anuncia 512 MB de RAM e OpenGL ES 1.1/2.0. Portanto, o perfil GLES 3.0 de `wgpu` não pode ser presumido nessa GPU. Eventual execução por software não comprova adequação ao orçamento do prop. [Product brief oficial](https://pip-assets.raspberrypi.com/categories/584-raspberry-pi-zero-2-w/documents/RP-008359-DS-1-raspberry-pi-zero-2-w-product-brief.pdf)

## Preparação Rust

Usar o [instalador oficial](https://rust-lang.org/tools/install/), conferir o ambiente e então fixar toolchain/dependências. Não executar um bootstrap não revisado como parte do inventário. A máquina de desenvolvimento compila; o Atom poderá receber o binário, evitando usar 2 GB para compilação e simulação simultâneas.

O candidato Linux é `x86_64-unknown-linux-gnu`, desde que o SO alvo seja de 64 bits. Conferir requisitos do target e da libc na versão escolhida. CPU de 64 bits não basta. Evitar `target-cpu=native` em um binário compilado no notebook para distribuição ao Atom. [Plataformas Rust](https://doc.rust-lang.org/rustc/platform-support.html)

Compatibilidade de libc também deve ser demonstrada: compilar numa distribuição recente e copiar o executável para uma antiga pode falhar. Usar ambiente de build compatível com o alvo ou outra estratégia documentada; não presumir que compilação cruzada fornece automaticamente linker/bibliotecas.

A combinação implementada fixa `wgpu` 30.0.1 e `winit` 0.30.13 no lockfile, com Rust 1.99.1. Isso não homologa o Atom. A linha 30 do `wgpu` foi consultada como referência documental. Antes de implementar, verificar o `rust-version` de cada dependência, compilar o conjunto, gravar `Cargo.lock` e registrar a combinação aceita. [Cargo: rust-version](https://doc.rust-lang.org/cargo/reference/rust-version.html)

## Pendências materiais

- Relatório do Atom, placa e SO reais.
- Modelo/controlador/barramento do display.
- Alimentação, temperatura e desempenho sustentado no gabinete de 10×10 cm.
- Sensores e alinhamento com o bico.
- Criação de contexto GPU e execução real do protótipo Rust.

Essas informações não podem ser comprovadas apenas por pesquisa na internet: pertencem à unidade física do projeto.
