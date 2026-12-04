# Retomada no PC pessoal — 2026-10-18

Motor **0.7.2**, implementação preservada. Este registro descreve a inspeção feita pelo agente e o roteiro ainda pendente no terminal normal do PC. Não substitui os resultados históricos de mouse/travessia, nem representa homologação do aparelho alvo.

## Ambiente observado

| Item | Resultado |
|---|---|
| Sistema | Fedora Linux 44, KDE Plasma, x86_64, kernel 7.1.3-201.fc44 |
| Sessão anunciada | Wayland, `wayland-0`, com `DISPLAY=:0` |
| GPU no PCI | AMD Polaris 20 XL / Radeon RX 580 2048SP, ID `1002:6fdf` |
| Driver de kernel | `amdgpu`, conforme `lspci -nnk` |
| Pacotes gráficos | Mesa Vulkan 26.1.4; loader e ferramentas Vulkan 1.4.341 |
| Compilador C | GCC 16.1.1; `cc` e `pkg-config` presentes |
| Rust | Cargo/rustc/rustup ausentes do PATH acessível; sem `.tools/` ou `target/` no início |
| Git | `git status` não reconheceu repositório utilizável; não houve inicialização ou commit |
| Acesso gráfico do agente | `/dev/dri` não exposto; `vulkaninfo --summary` com o ambiente da sessão falhou ao conectar ao X server |
| Vulkan sem janela | Enumerou somente llvmpipe, tipo CPU, Mesa 26.1.4 / LLVM 22.1.8; outros ICDs emitiram avisos/erros |
| Bootstrap Rust | Falhou com `curl: (6) Could not resolve host: static.rust-lang.org`, antes de instalar a toolchain |

Logs: [ambiente](ambiente.txt), [bootstrap](bootstrap.txt) e [Vulkan sem janela](vulkan-sem-janela.txt). A consulta sem janela usou `env -u DISPLAY -u WAYLAND_DISPLAY vulkaninfo --summary`; as variáveis foram removidas somente desse processo. Nenhuma configuração global foi alterada.

A identificação PCI não comprova acesso à GPU pelo aplicativo. A ausência dos dispositivos e a falha de conexão dentro do ambiente restrito também não demonstram defeito no driver do PC. A enumeração llvmpipe não testa os shaders do projeto, a janela, o mouse ou FPS na Radeon.

## Estado das verificações

| Verificação | Estado nesta retomada |
|---|---|
| Leitura das instruções, contexto, transferência, README e manuais do recurso | Concluída |
| Inspeção do ambiente e tentativa de bootstrap | Concluída, com os limites acima |
| Preservação dos fontes, perfis, scripts e manifests | Conferida por SHA-256 antes/depois da preparação documental |
| Formatação, Clippy e testes Rust | Não executados: toolchain indisponível |
| Compilação release e enumeração pelo wgpu | Não executadas |
| Testes gráficos explícitos e `--walk-demo` | Não executados |
| Janela, mouse, teclado, colisões e ida/volta interativa | Pendentes no terminal normal do PC |

Os 72 testes citados no contexto são resultados anteriores. A leitura atual confirmou quatro testes de mouse em `crates/portal-desktop/src/mouse_navigation.rs`, incluindo ida/volta pelo controlador corporal, mas não os executou. As mudanças desta retomada se limitam ao contexto e a esta pasta documental; versão, matemática, implementação e dependências permanecem iguais. A [conferência de preservação](preservacao.txt) confirmou os hashes dos 93 arquivos inventariados antes das alterações documentais; os links locais dos dois documentos alterados também foram verificados.

## Preparar no terminal normal do Fedora

Na raiz do projeto, executar em sequência; se algum comando falhar, guardar o primeiro erro antes de prosseguir:

```bash
bash scripts/bootstrap-rust.sh &&
bash scripts/cargo.sh fetch --locked &&
bash scripts/check.sh --offline &&
bash scripts/run.sh desktop --list-adapters --backend vulkan
```

O bootstrap usa a toolchain fixada, Rust 1.99.1, dentro de `.tools/`; não altera o PATH global. A compilação inicial e os downloads podem demorar. O `fetch` precisa de rede e precede a checagem offline. A lista de adaptadores pode conter a Radeon e llvmpipe: conferir também o relatório impresso ao abrir a janela para identificar o adaptador efetivamente selecionado. O roteiro não usa `--fallback`.

## Testar mouse e ida/volta

Para registrar uma sessão em pasta nova, usar Bash na raiz do projeto:

```bash
mkdir -p output/logs
retomada_dir=$(mktemp -d output/logs/retomada-pc-20261018-XXXXXX)
set -o pipefail
bash scripts/run.sh desktop \
  --config config/network/traversal.toml \
  --mouse-controls --backend vulkan 2>&1 | tee "$retomada_dir/mouse.txt"
```

Depois de abrir, executar os passos abaixo. Os resultados esperados são critérios de teste, ainda não observações desta máquina.

1. Mover o cursor para dentro da cena. Segurar o esquerdo brevemente e soltar: deve caminhar e parar, sem disparar. Arrastar com o direito: deve orientar a câmera sem capturar o cursor. A roda deve avançar/recuar brevemente; sem botões pressionados, não deve haver caminhada contínua.
2. Pressionar **R** para voltar à posição inicial e ao destino ALPHA. Clicar a roda ou pressionar **Enter**. Aguardar **STABLE**; carga, voo e abertura levam aproximadamente 3,6 s de simulação. Não usar o tempo de relógio como critério de prontidão.
3. Manter o esquerdo para andar reto pelo centro da abertura e soltá-lo após sair. O HUD deve mostrar **CROSSED 1**, e o terminal deve emitir um evento `human_traversal` com `from_exit: false`.
4. Com o esquerdo solto, arrastar horizontalmente com o direito por cerca de metade da largura da imagem para girar 180°. Se atingir a borda, soltar o direito, reposicionar o cursor e continuar. Alinhar com a abertura, segurar o esquerdo e retornar. Esperado: **CROSSED 2** e um segundo evento com `from_exit: true`.
5. Fora do plano do portal e em piso livre, testar **Esc**, saída do cursor da cena, perda de foco por **Alt+Tab**, redimensionamento e pausa por **P** durante a caminhada. Ao retornar/retomar sem pressionar novamente os controles, o movimento horizontal deve permanecer parado. Pausar deve congelar o avanço; gravidade/salto não são cancelados apenas por parar a caminhada.
6. Reiniciar com **R**. Sem disparar, andar até a parede: ela deve bloquear o corpo. Testar também uma caixa do cenário. Depois, conferir **WASD**, **Shift**, **Ctrl** e **Espaço**. Neste modo, Espaço salta; Enter dispara. Fechar a janela pelo **X**.

Após fechar, consultar os eventos da sessão no mesmo terminal:

```bash
rg '"type":"human_traversal"' "$retomada_dir/mouse.txt"
```

Sem reiniciar entre os passos 2–4, uma ida e volta deve produzir dois eventos, um em cada sentido. O HUD volta a zero ao reiniciar. **F12** salva uma captura em `output/previews/`; um log de travessia confirma o controlador, mas a qualidade visual e os gestos precisam ser observados na janela.

Para conferir a saída girada, após concluir ALPHA, usar **R**, **Tab** para BETA, disparar e repetir a ida/volta. GAMMA é uma âncora não confirmada e deve bloquear o disparo. O emissor continua fixo, mesmo com o personagem em outra posição.

Os outros modos permanecem disponíveis em janelas separadas: retirar `--mouse-controls` ativa o perfil de teclado; `--touch-controls` com `config/network/mobile.toml` ativa o painel mobile. Não combinar as duas flags de mouse/painel.

## Diagnóstico adicional se necessário

Depois da toolchain e da enumeração funcionarem, uma ida/volta com quadros GPU sem janela pode ajudar a separar o controlador/renderização dos eventos da sessão gráfica:

```bash
bash scripts/run.sh desktop --walk-demo \
  --config config/network/traversal.toml --backend vulkan \
  --no-optics --output "$retomada_dir/travessia-sem-janela"
```

O destino deve ser uma pasta ainda inexistente; `retomada_dir` é a pasta criada no roteiro anterior. Conferir `passed`, os dois eventos e o adaptador em `report.json`. Esse roteiro não injeta gestos reais de mouse e não substitui os passos interativos. Os quatro testes gráficos `ignored` exigem adaptador fallback apropriado e permanecem fora da checagem padrão.

Ao continuar, registrar saída da preparação, adaptador selecionado, estado de `CROSSED`, funcionamento dos gestos e qualquer erro. Preservar estes logs iniciais e adicionar novas evidências separadamente. Manuais: [mouse](../../controles-mouse.md) e [corpo/travessia](../../movimentacao-e-travessia.md).
