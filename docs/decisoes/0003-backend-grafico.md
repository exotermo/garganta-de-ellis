# ADR 0003 — Escolher backend por capacidades medidas

**Estado:** implementado com wgpu 30.0.1 e winit 0.30.13; Vulkan offscreen testado por software. Janela e Atom ainda pendentes de homologação.

## Decisão

Começar com textura, fragment shader e HUD sem compute obrigatório. Núcleo e renderer CPU funcionam sem GPU. O experimento gráfico registra capabilities, superfície e comportamento sustentado. [Backend wgpu 30](https://docs.rs/wgpu/30.0.0/wgpu/enum.Backend.html), [limites](https://docs.rs/wgpu/30.0.0/wgpu/struct.Limits.html)

Vulkan e GLES são avaliados onde disponíveis. Não prometer fallback automático: ele exige compilação do backend, capacidades suficientes e tratamento na aplicação. Se necessário, comparar OpenGL/GLES direto ou framebuffer CPU no Atom.

## Alternativas e consequências

Vulkan direto dá responsabilidades explícitas de sincronização e pode causar baixo desempenho se usado incorretamente. Não há gargalo medido que justifique esse investimento agora. [Khronos](https://docs.vulkan.org/guide/latest/synchronization.html)

GLES documentado pelo `wgpu` requer 3.0; Zero 2 W anuncia GLES 2.0, portanto terá um caminho próprio de HUD/reprodução. Não criar múltiplos renderers completos antes da necessidade comprovada.

## Evidência necessária para fechar

Inventário do Atom, teste de janela/textura, resize, limites/features, identificação de driver, memória e sessão sustentada. Registrar versões exatas e revisar esta ADR após P4.

## Implementação desta decisão

O [motor Rust](../motor-rust.md) e o [relatório de execução](../resultado-implementacao.md) registram a materialização e os limites desta decisão. Atom, sensores e display físico permanecem pendentes.
