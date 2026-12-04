# Fontes primárias e registro de evidências

Consulta: **2026-10-16**. As conclusões são resumos próprios. Especificações de produto não substituem inspeção da unidade; documentação de API não comprova compatibilidade de uma combinação hardware/driver.

Veja também o [relatório de validação documental](validacao-documental.md) e as [contas de referência recalculadas](verificacao-numerica.json).

## Hardware

| ID | Fonte | Afirmação sustentada / limite |
|---|---|---|
| H01 | [Intel x5-Z8300](https://www.intel.com/content/www/us/en/products/sku/87383/intel-atom-x5z8300-processor-2m-cache-up-to-1-84-ghz/specifications.html) | 4 núcleos, 1,44 GHz base, até 1,84 GHz burst, memória listada; não identifica nossa placa |
| H02 | [Intel x5-Z8350](https://www.intel.com/content/www/us/en/products/sku/93361/intel-atom-x5z8350-processor-2m-cache-up-to-1-92-ghz/specifications.html) | Até 1,92 GHz burst; não garantia de clock sustentado |
| H03 | [Kernel Linux: i915](https://www.kernel.org/doc/html/latest/gpu/i915.html) | Responsabilidades do driver Intel no kernel; não decide a versão de API do usuário |
| H04 | [Mesa 25.2 release notes](https://docs.mesa3d.org/relnotes/25.2.0.html) | Versão da API reportada depende do driver; não usar número global do Mesa como prova |
| H05 | [Zero 2 W: product brief](https://pip-assets.raspberrypi.com/categories/584-raspberry-pi-zero-2-w/documents/RP-008359-DS-1-raspberry-pi-zero-2-w-product-brief.pdf) | 512 MB, GLES 1.1/2.0; perfil próprio para o prop |
| L01 | [Inventário local](ambiente-desenvolvimento.txt) | Fedora/notebook, pacotes, PATH e visibilidade de dispositivos; nenhuma medição no Atom |

## Rust e arquitetura

| ID | Fonte | Uso |
|---|---|---|
| T01 | [Livro Rust: ownership](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html) | Verificação de ownership pelo compilador; não prova física correta |
| T02 | [Cargo: workspaces](https://doc.rust-lang.org/cargo/reference/workspaces.html) | Organização dos pacotes Rust |
| T03 | [Rust: platform support](https://doc.rust-lang.org/rustc/platform-support.html) | Verificar target/SO ao preparar build |
| T04 | [Cargo: rust-version](https://doc.rust-lang.org/cargo/reference/rust-version.html) | Registrar compatibilidade da toolchain e dependências |
| T05 | [Instalação Rust](https://rust-lang.org/tools/install/) | Origem oficial da preparação futura; não instalada nesta entrega |
| A01 | [Cockburn: arquitetura hexagonal](https://alistair.cockburn.us/hexagonal-architecture/) | Isolar aplicação e tecnologias por portas/adaptadores |
| A02 | [Fiedler: Fix Your Timestep](https://gafferongames.com/post/fix_your_timestep/) | Acumulador, passo fixo e interpolação; política de atraso do projeto é decisão própria |

## Gráficos

| ID | Fonte | Uso |
|---|---|---|
| G01 | [wgpu Backend 30.0.0](https://docs.rs/wgpu/30.0.0/wgpu/enum.Backend.html) | APIs e mínimos documentados por backend |
| G02 | [wgpu Limits 30.0.0](https://docs.rs/wgpu/30.0.0/wgpu/struct.Limits.html) | Consultar limites e pedir os requisitos necessários |
| G03 | [wgpu DownlevelCapabilities 30.0.0](https://docs.rs/wgpu/30.0.0/wgpu/struct.DownlevelCapabilities.html) | Suporte parcial exige consulta de capacidades |
| G04 | [winit oficial](https://github.com/rust-windowing/winit) | Janela e eventos; biblioteca distinta do renderer |
| G05 | [Khronos: sincronização Vulkan](https://docs.vulkan.org/guide/latest/synchronization.html) | Responsabilidade explícita do aplicativo e complexidade associada |
| G06 | [wgpu oficial](https://github.com/gfx-rs/wgpu#supported-platforms) | Visão das plataformas e suporte; branch móvel, não versão homologada |

A linha 30 é referência documental, não dependência já selecionada ou compilada. Não congelar versões com base apenas na documentação `latest`.

## Física, métodos e matemática

| ID | Fonte | Uso |
|---|---|---|
| N01 | [NIST CODATA 2022: tabela](https://physics.nist.gov/cuu/Constants/Table/allascii.txt) | `c`, `G` e incerteza de `G`; confirmar edição no cabeçalho |
| N02 | [NIST: gravidade padrão](https://physics.nist.gov/cgi-bin/cuu/Value?gn%7Csearch_for=acceleration+gravity) | `g_n=9,80665 m/s²` convencional exato |
| N03 | [NASA: drag equation](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/drag-equation/) | Forma escalar da força de arrasto e área de referência |
| N04 | [NASA: Bernoulli](https://www.grc.nasa.gov/www/k-12/airplane/bern.html) | Relação ideal de pressão/velocidade com hipóteses |
| N05 | [COMSOL 6.4: non-Newtonian flow](https://doc.comsol.com/6.4/doc/com.comsol.help.cfd/cfd_ug_fluidflow_single.06.085.html) | Lei constitutiva de potência, espessamento e limites |
| N06 | [NASA: deformação/ruptura de gotas](https://ntrs.nasa.gov/api/citations/20110006379/downloads/20110006379.pdf) | Fenômenos omitidos pelo modelo esférico efetivo |
| N07 | [James et al., 2015](https://arxiv.org/html/1502.03809v1) | Métrica de Ellis, distinção de Dneg e construção de imagens por geodésicas |
| N08 | [Fiedler: Integration Basics](https://gafferongames.com/post/integration_basics/) | Implementação RK4 e discussão de escolha do integrador |
| N09 | [NIST TN 1297: propagação de incerteza](https://www.nist.gov/pml/nist-technical-note-1297/nist-tn-1297-appendix-law-propagation-uncertainty) | Aproximação linear e covariâncias |
| S01 | [ST: VL53L1X](https://www.st.com/en/imaging-and-photonics-solutions/vl53l1x.html) | Exemplo de sensor ToF; sem escolha de compra ou garantia no nosso cenário |
| M01 | [W3C MathML Core, snapshot 2025-06-24](https://www.w3.org/TR/2025/CR-mathml-core-20250624/) | Estrutura de apresentação MathML e namespace; snapshot Candidate Recommendation |

## Calibração offline — consulta em 2026-10-16

| ID | Fonte primária | Uso e limite |
|---|---|---|
| C01 | [NIST — Nonlinear Least Squares Regression](https://www.itl.nist.gov/div898/handbook/pmd/section1/pmd142.htm) | Iteração, inicialização, mínimos locais e sensibilidade a observações extremas |
| C02 | [NIST — Data analysis and model validation](https://www.itl.nist.gov/div898/handbook/mpc/section3/mpc365.htm) | Ponderação, inspeção de resíduos e adequação do modelo; não certifica nosso ajuste |
| C03 | [Ceres — Covariance Estimation](https://ceres-solver.readthedocs.io/latest/nnls_covariance.html) | Posto do Jacobiano, escala dos resíduos e hipóteses de covariância; não calculamos intervalos de confiança |
| C04 | [Ceres — Modeling Non-linear Least Squares](https://ceres-solver.readthedocs.io/latest/nnls_modeling.html) | Forma da perda de Huber e redução de influência de erros extremos; nosso solver é próprio em Rust |

A separação por disparos, grade de inicialização, normalização, amortecimento e limites de aprovação são decisões deste projeto. Elas estão explicitadas no [manual de calibração](../calibracao.md) e nas pastas MathML [25](../matematica/25-ajuste-parametros/README.md) e [26](../matematica/26-validacao-calibracao/README.md). Nenhuma dessas fontes demonstra precisão no aparelho; [o resultado atual](../resultado-calibracao.md) usa somente observações sintéticas.

## Ambiente e sólidos — consulta em 2026-10-16

| ID | Fonte primária | Uso e limite |
|---|---|---|
| E01 | [NPL — dew point and relative humidity](https://www.npl.co.uk/resources/q-a/dew-point-and-relative-humidity) | Definição de RH e Magnus sobre água líquida; referência de fase e domínio explicitados |
| E02 | [NASA POWER — relative humidity](https://power.larc.nasa.gov/docs/methodology/meteorology/relative-humidity/) | Mistura ideal e constantes específicas 287,05/461,5; não usamos a API ou dados meteorológicos do serviço |
| E03 | [NASA Glenn — equation of state](https://www1.grc.nasa.gov/beginners-guide-to-aeronautics/equation-of-state/) | Relação entre pressão, temperatura e densidade de gás ideal |
| E04 | [PBRT 4 — Basic Shape Interface, Ray–Bounds Intersections](https://www.pbr-book.org/4ed/Shapes/Basic_Shape_Interface) | Interseção de raio com caixas por intervalos de planos paralelos e escolha do primeiro contato |

Rajada senoidal, mínimo de passos por período, caixas sólidas, envelope e limites de disparo são escolhas próprias; não são previsões meteorológicas ou comprovação física. Detalhes em [ambiente e disparo](../ambiente-e-disparo.md) e MathML [27](../matematica/27-atmosfera-umida/README.md), [28](../matematica/28-vento-rajadas/README.md), [29](../matematica/29-distancia-solidos/README.md) e [30](../matematica/30-condicoes-disparo/README.md).

## Fluidos visuais — consulta em 2026-10-16

| ID | Fonte primária | Uso e limite |
|---|---|---|
| F01 | [Müller, Charypar e Gross, 2003](https://matthias-research.github.io/pages/publications/sca03.pdf) | Kernels SPH e representação de campos por partículas; não adotamos seu solver completo |
| F02 | [Macklin e Müller — Position Based Fluids, 2013](https://matthias-research.github.io/pages/publications/pbf_sig_preprint.pdf) | Restrições de densidade, pressão artificial e XSPH; a variante implementada usa compressão positiva e coeficientes próprios |
| F03 | [Green, NVIDIA — Screen Space Fluid Rendering for Games, 2010](https://developer.download.nvidia.com/presentations/2010/gdc/Direct3D_Effects.pdf) | Profundidade de partículas, filtro bilateral e normais; consultado também pelo trecho indexado da apresentação quando a abertura direta falhou |
| F04 | [PBRT 4 — Specular Reflection and Transmission](https://www.pbr-book.org/4ed/Reflection_Models/Specular_Reflection_and_Transmission) | Snell e Fresnel dielétrico do material |
| F05 | [PBRT 4 — Transmittance](https://www.pbr-book.org/4ed/Volume_Scattering/Transmittance) | Atenuação exponencial por caminho; não implementamos todo o transporte volumétrico |

O [manual](../renderizacao-fluidos.md) distingue essas referências das escolhas de passo, orçamento, colisões, coesão, material e reconstrução. O [resultado](../resultado-fluidos.md) verifica a implementação própria, sem reivindicar desempenho dos artigos ou precisão física de um fluido não medido. PDFs alternativos tentados para o artigo de fluxo de curvatura não foram usados como evidência positiva; o código usa filtro bilateral e não fluxo de curvatura.

## Derivações, escolhas e comportamento próprio

As pastas MathML distinguem equações de referência de escolhas do projeto. Volume esférico, geometria de elipse, cruzamento de plano, projeção de câmera, contabilidade de energia/volume, orçamento de dados e formas normalizadas das geodésicas são desenvolvidos a partir das hipóteses declaradas.

`E*=b c⁴/G` é análise dimensional própria nesta especificação, sem reivindicar energia total/custo físico de Morris–Thorne. O indicador percentual de estabilidade é regra fictícia. Nenhuma fonte comprova um dispositivo físico de portais.

## Atualização de implementação

Rust 1.99.1, wgpu 30.0.1 e winit 0.30.13 foram usados nesta implementação. O [relatório de execução](../resultado-implementacao.md) registra build, testes e diagnóstico efetivos. As limitações abaixo descrevem a pesquisa inicial, anterior ao código; apenas os itens explicitamente resolvidos no relatório mudaram de estado.

## Limites da pesquisa inicial e verificações então pendentes

- Inspeção do Atom, display e sensores: não disponíveis nesta sessão.
- Contexto GL/GLES/Vulkan: não criado no ambiente do agente; `/dev/dri` não visível.
- Build Rust: não executado, pois toolchain não está no PATH e não existe workspace.
- Desempenho e precisão experimental: requerem implementação e dados.
- Algumas URLs tentativas de páginas específicas de drivers Mesa e manual GNU GSL não puderam ser recuperadas; não foram usadas como evidência positiva. O catálogo usa a referência de integração primária acima e explicita derivações.
- Modelo/versão exatos de pacotes futuros: fechar com compilação, `Cargo.lock` e teste no alvo.

## Resultado da revisão do README anterior

| Afirmação anterior | Correção |
|---|---|
| Motor Python instalado por `setup.sh` | Havia apenas esqueleto; script citado inexistente; Rust será a implementação |
| Ambos Atoms até 1,92 GHz e LPDDR3 | Diferenciar SKU e usar dados Intel; inspecionar placa |
| RK4 fixo garante estabilidade | Exigir convergência e tratamento de eventos |
| Lei de potência endurece/evita respingos | Limitar a viscosidade aparente sob cisalhamento |
| Ellis é a mesma geometria de Interstellar | Distinguir Ellis da métrica Dneg |
| Cálculo da energia real de abertura | Exibir escala dimensional, sem alegar custo físico conhecido |
| Zero 2 W roda o mesmo renderer por simples adaptador | Perfil GLES incompatível com a suposição; avaliar caminho próprio |
| Carga completa em 2 s a 5 MW para 300 MJ | 10 MJ em 2 s, 60 s para capacidade completa ideal |
