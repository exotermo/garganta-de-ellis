# Fontes e decisões da renderização GPU

Consulta em 2026-10-16. A API compilada está fixada em **wgpu 30.0.1** pelo `Cargo.lock`; a documentação pública consultada anuncia 30.0.0. Conferimos assinaturas também no código local dessa dependência: `api/render_pipeline.rs`, `api/pipeline_layout.rs`, `api/buffer.rs` e nos tipos correspondentes. A validação dos shaders e o ensaio fora da tela verificam a integração concreta.

| Fonte primária | Informação usada | Aplicação e limite |
|---|---|---|
| [NVIDIA — Fluid Simulation in Alice: Madness Returns, pp. 2–10](https://developer.download.nvidia.com/tools/docs/Fluid_Rendering_Alice.pdf) | Quads esféricos, profundidade, filtro bilateral, normais e espessura aditiva | Fundamenta a reconstrução em espaço de tela; aqui PBF continua na CPU e a espessura usa corda esférica corrigida por volume |
| [wgpu — TextureFormat](https://wgpu.rs/doc/wgpu/enum.TextureFormat.html) e [implementação dos formatos](https://wgpu.rs/doc/src/wgpu_types/texture/format.rs.html) | Formatos, usos e capacidades de filtragem/blending | Verificação efetiva por adaptador, sem presumir capacidades pelo nome Vulkan/GLES |
| [PBRT 4 — Reflection and Transmission](https://www.pbr-book.org/4ed/Reflection_Models/Specular_Reflection_and_Transmission) | Fresnel dielétrico e Snell | Superfície frontal; não um transporte completo entre múltiplas interfaces |
| [PBRT 4 — Transmittance](https://www.pbr-book.org/4ed/Volume_Scattering/Transmittance) | Atenuação exponencial por caminho homogêneo | Espessura visual aproximada, coeficientes ilustrativos |

A técnica de profundidade/espessura é consolidada; a máscara do portal, dois campos de fase oposta, pulse de impacto, faíscas, bloom e cores são **decisões desta implementação**, sem alegação de equivalência física com portais ou plasma. Os cálculos completos e limites estão no catálogo MathML 35–38 e no [manual](../renderizacao-gpu.md).

Precisão derivada: um float binário de 16 bits tem 10 bits explícitos de fração; no intervalo [4,8), o incremento é `2^(2−10)=0,00390625 m`. A profundidade frontal e seus filtros usam 32 bits para evitar essa quantização em gotas milimétricas. Não há dependência de filtragem/blending de float de 32 bits.

Memória derivada: três alvos RGBA32 (48 B/pixel), Z32 (4), espessura e HDR RGBA16 (16), dois bloom RGBA16 em meia resolução (~4), overlay RGBA8 (4): ~76 B/pixel. Multiplicar por WH fornece apenas a estimativa das texturas; a medição no aparelho está adiada.

Evidências desta versão ficam em [gpu/](gpu/): relatório da sequência, testes e verificação documental. Não se transferem resultados de software Vulkan para uma GPU física ou para um monitor.
