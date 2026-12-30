# Transferir e retomar no PC pessoal

Preparação em **2026-10-18**, motor **0.7.2**. O código não foi reimplementado ou alterado para outro sistema nesta entrega. O contexto de trabalho está em [CONTEXTO.md](CONTEXTO.md), e as orientações para o agente ficam em [AGENTS.md](../AGENTS.md).

## Levar os arquivos

O pacote preparado na máquina de origem fica em `output/transfer/portal-sim-v0.7.2.zip`, com o checksum ao lado em `portal-sim-v0.7.2.zip.sha256`. Copie os dois para o PC pessoal e extraia em uma pasta nova. O ZIP contém uma raiz `portal-sim/`.

O pacote inclui código Rust, Cargo.toml/lockfile/toolchain, `.cargo/config.toml`, `.gitignore`, scripts, perfis, cenários, dados sintéticos de calibração, assets, documentação, equações e imagens/logs preservados em `docs/`. Inclui também os dois arquivos de contexto citados acima. Não exige o caminho ou o nome do usuário da máquina antiga.

Ficam fora do pacote:

- `.tools/` e `target/`: toolchain/cache/binários Linux e arquivos de compilação, cerca de 11 GB observados na origem; precisam ser preparados/recriados para o sistema de destino.
- `output/`: execuções e capturas geradas; os exemplos e relatórios preservados em `docs/` continuam incluídos.
- `.git/`: na origem não havia commit, apenas arquivos de trabalho não rastreados. O ZIP é uma cópia de trabalho, não um clone com histórico.
- `.venv/`, caches e estado local do agente, incluindo `.codex/`, `.agents/` e `.aws/`. O diretório pessoal `~/.codex` também não faz parte da transferência.

Não use `git clone` ou `git archive` como substituto deste pacote enquanto as alterações não tiverem sido registradas em commits. Nenhum commit foi criado nesta preparação. No PC pessoal, o versionamento poderá ser configurado a partir da cópia extraída.

Copiar a pasta inteira também leva os documentos de contexto, desde que os arquivos ocultos necessários não sejam omitidos. Porém, pode carregar caches/binários da máquina anterior sem utilidade no destino. O ZIP preparado transporta os fontes e a documentação sem esses diretórios.

### Conferir o ZIP

No Linux, na pasta que recebeu o ZIP e seu checksum:

```bash
sha256sum -c portal-sim-v0.7.2.zip.sha256
```

No PowerShell, compare o resultado com a sequência hexadecimal do arquivo `.sha256`:

```powershell
Get-FileHash .\portal-sim-v0.7.2.zip -Algorithm SHA256
```

Os arquivos do pacote foram comparados com a cópia de origem e a integridade ZIP foi verificada antes da entrega. Esse teste verifica a cópia; não testa o motor no PC de destino. Se o projeto receber alterações depois da geração do ZIP, gere uma nova cópia antes de transferir.

## Retomar a conversa de trabalho

Abra **a raiz extraída `portal-sim`** no Codex/editor, na sua conta do PC pessoal. O arquivo `AGENTS.md` foi feito para orientar a nova sessão; ele aponta para o contexto persistido. Esse mecanismo de instruções por projeto é descrito na [documentação oficial do Codex](https://learn.chatgpt.com/docs/agent-configuration/agents-md).

Envie este texto na nova sessão:

> Leia AGENTS.md, docs/CONTEXTO.md e docs/TRANSFERENCIA.md. Estou continuando o portal-sim 0.7.2 no meu PC pessoal. Preserve a implementação existente em Rust e a distinção entre modelos físicos e regras fictícias. Primeiro confira o ambiente desta máquina, prepare e execute as verificações adequadas e me ajude a testar o modo mouse e a travessia. Mantenha as medições no aparelho alvo para a última etapa. Atualize o contexto com os resultados reais desta retomada.

Isso recupera a intenção, as decisões e o estado descritos em arquivos. Não importa o histórico integral desta conversa nem transfere autenticação do Codex. Os relatórios históricos pertencem ao ambiente antigo e não substituem a conferência da máquina nova.

## Preparar a execução

O sistema do PC pessoal ainda não estava confirmado ao escrever este guia. A implementação foi construída e testada em Linux x86_64. Há caminhos iniciais abaixo para Linux e Windows; **Windows/macOS ainda não foram homologados**. Não há runtime Python obrigatório no motor.

A toolchain é **Rust 1.99.1** com rustfmt/Clippy, fixada em `rust-toolchain.toml`. Instalação e requisitos devem seguir o [site oficial do Rust](https://rust-lang.org/tools/install/). A primeira preparação precisa de rede para obter toolchain e dependências; use `--offline` somente depois de preencher os caches.

### Linux x86_64

Dentro da raiz extraída:

```bash
# Opcional se Rust/rustup já estiverem instalados e configurados no sistema.
# Este bootstrap instala a toolchain em .tools/ no projeto.
bash scripts/bootstrap-rust.sh

# Baixar dependências preservando o lockfile.
bash scripts/cargo.sh fetch --locked

# Formatação, Clippy e testes, agora com cache disponível.
bash scripts/check.sh --offline

# Enumerar adaptadores sem abrir janela.
bash scripts/run.sh desktop --list-adapters --backend vulkan

# Abrir o modo mouse, último recurso solicitado.
bash scripts/run.sh desktop --config config/network/traversal.toml --mouse-controls --backend vulkan
```

O som do desktop (cpal) precisa dos cabeçalhos do ALSA para compilar: `alsa-lib-devel` no Fedora, `libasound2-dev` no Debian/Ubuntu. Instale-os com o gerenciador de pacotes da distribuição. No Windows, o cpal usa o WASAPI e não precisa de pacote extra.

O wrapper usa `.tools/` se encontrar uma instalação local; caso contrário, usa o Cargo do sistema. O bootstrap fornecido só atende Linux x86_64. Se faltar linker, biblioteca gráfica ou loader Vulkan, registre o erro e identifique a distribuição/GPU antes de escolher pacotes. Não instale no novo PC os mesmos drivers da máquina anterior apenas porque aparecem nos relatórios.

### Windows nativo / PowerShell

Instale Rust/rustup para a arquitetura do seu PC pelo site oficial. O alvo MSVC exige linker e componentes do Windows SDK; a instalação é descrita nos [pré-requisitos oficiais do rustup](https://rust-lang.github.io/rustup/installation/windows-msvc.html). Prepare os componentes indicados pelo instalador. Isso não muda a linguagem do projeto para C++.

Abra um novo PowerShell após instalar, entre na raiz extraída e use Cargo diretamente. Os scripts `.sh` e os executáveis Linux não são o caminho nativo do Windows.

```powershell
# Substitua pelo caminho onde extraiu o projeto.
Set-Location 'C:\Projetos\portal-sim'

rustc --version
cargo --version
cargo fetch --locked
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace

# Inspeção e tentativa de execução nativa; ainda sem homologação Windows.
cargo run --locked --release -p portal-desktop -- --list-adapters --backend vulkan
cargo run --locked --release -p portal-desktop -- --config config/network/traversal.toml --mouse-controls --backend vulkan
```

O rustup considera a toolchain fixada na pasta. Se houver falha, preserve a mensagem completa e diagnostique toolchain/linker/backend antes de trocar versões ou modelos do motor. Os logs Linux incluídos não garantem que todos os testes e dependências compilarão no Windows sem ajuste.

Usar WSL muda o ambiente de execução para Linux e não comprova execução nativa no Windows. O suporte de janela/GPU desse ambiente também precisa ser conferido na máquina em uso.

### macOS ou outra arquitetura

Inspecione a configuração antes de propor execução. O bootstrap é Linux x86_64, e as features atuais de wgpu habilitam Vulkan/GLES, **não Metal ou DX12**. Uma adaptação de backend pode ser necessária; não foi feita nesta transferência. A compilação e a configuração devem ser verificadas pelo agente no destino, preservando o núcleo Rust.

## O que conferir ao abrir

1. Registrar SO, arquitetura e versões das ferramentas; depois enumerar adaptadores e identificar o backend disponível.
2. Rodar os testes do workspace. O registro anterior é de **72 testes passando em 0.7.2**, não uma medição do PC pessoal.
3. Abrir `traversal.toml`, clicar a roda ou pressionar Enter para disparar, aguardar `STABLE`, caminhar e voltar pelo portal. Confirmar colisões, soltura dos botões e pausa/perda de foco.
4. Registrar resultados novos separadamente e atualizar `CONTEXTO.md`. Não substituir os relatórios antigos por resultados ainda não medidos.

No modo mouse, esquerdo mantido caminha, direito arrastado olha, roda avança/recua em passos, clique da roda dispara e Esc para. Manuais: [mouse](controles-mouse.md), [teclado/corpo](movimentacao-e-travessia.md) e [mobile](controles-mobile.md).

Os quatro testes gráficos explícitos exigem um adaptador Vulkan fallback apropriado e não fazem parte da checagem automática normal. Executá-los com `--ignored` é um diagnóstico adicional; falhar por indisponibilidade desse adaptador não é o mesmo que falhar a suíte numérica. A opção `--cpu-renderer` não oferece o personagem/travessia GPU como substituto automático.

Calibração e medição no dispositivo físico alvo continuam para a última etapa, conforme a decisão do usuário.
