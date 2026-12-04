# Resultado: partículas e fluido visual

Motor Rust **0.3.0**, entrega de 2026-10-16. O solver visual PBF, a reconstrução de superfície e o material líquido foram implementados, executados e inspecionados. A balística calibrável e a contabilidade permanecem no núcleo. Não houve medição no aparelho ou validação hidrodinâmica experimental nesta entrega.

## Entregue e verificado

| Entrega | Resultado |
|---|---|
| Partículas | Emissão por evento aceito, volume nominal por partícula, idade, orçamento e reset |
| Solver visual | Vizinhança por células, Poly6/Spiky, restrições de compressão, pressão artificial, coesão e XSPH |
| Ambiente/contatos | Gravidade e resposta ao vento do corpo efetivo, chão, parede finita e caixas |
| Superfície | Profundidade/espessura, filtro bilateral, normais e oclusão por sólidos |
| Material | Fresnel/Snell, refração aproximada, absorção por caminho, brilho GGX e ambiente procedural |
| Uso | HUD, inspeção ampliada, visão de partículas, câmera lenta e exportação de bancada |
| Documentação | Manual, perfil visual, fontes primárias e MathML 31–34, totalizando 34 famílias |

**43 testes passaram** em todo o workspace: 31 no núcleo, oito no renderer e quatro workflows CLI. Os cinco novos testes do renderer verificam redução de compressão, simetria simples, colisões, ciclo de vida, limites ópticos, oclusão, independência de frequência de desenho e reset. O novo teste CLI executa a bancada, confere quadros dinâmicos/relatório/CSV e recusa sobrescrita ou parâmetros fora do orçamento.

Formatação, Clippy com warnings como erro, build release dos quatro pacotes e Rustdoc também passaram, offline e com lockfile. Registros: [checks](pesquisa/checks-fluidos.txt), [build](pesquisa/build-fluidos.txt), [Rustdoc](pesquisa/rustdoc-fluidos.txt) e [verificação documental/MathML](pesquisa/fluidos/docs-verification.json).

Os PNGs foram inspecionados antes e depois de ajustar suavização, iluminação das bordas e filtragem do piso distante. O GIF foi empacotado dos PNGs gerados pelo motor, sem IA ou assets de líquido externos. [Metadados da animação](pesquisa/fluidos/animation.json).

## Bancada renderizada

```bash
bash scripts/run.sh fluid-demo --particles 512 --seconds 1 --frames 24 --output output/fluids/meu-teste
```

Use uma pasta nova. O ensaio preservado foi executado em `output/fluids/verified`, com:

- 512 partículas presentes no início e no final, sem descarte por orçamento ou expiração.
- 480 subpassos de `1/480 s`, totalizando 1 s de tempo simulado.
- Volume nominal total de `0,002985984 m³`, aproximadamente 2,986 L, independente da dose do dispositivo.
- 24 quadros de superfície em 640×480, mais visão final por partículas e CSV.
- Razão máxima de densidade estimada no último passo de `1,02849`; pico registrado após subpassos de `1,08123`.
- Cerca de **5,55 s** de execução local, incluindo simulação, reconstrução, sombreamento e exportação de todos os arquivos. Esse número não é FPS de apresentação, custo isolado do solver nem desempenho no Atom.

A razão de densidade é uma estimativa do kernel normalizado. Ela não mede compressibilidade experimental nem garante o mesmo erro para outras condições; vizinhança de superfície/fronteira, regularização e limites de correção afetam o valor.

![Fluido animado gerado pelo motor](imagens/fluido-pbf.gif)

![Superfície do líquido após o primeiro contato](imagens/fluido-superficie.png)

![Estado final exibido como partículas, sem suavização](imagens/fluido-particulas.png)

Evidências: [resumo e hashes](pesquisa/fluidos/summary.json), [relatório completo com configuração](pesquisa/fluidos/report.json) e [partículas finais](pesquisa/fluidos/particles-final.csv).

## Disparo do dispositivo

O [perfil de inspeção](../config/visual/liquid.toml) começa carregado, usa 384 partículas por dose e aproxima a câmera da parede para mostrar uma quantidade de 15 mL em 640×480. O material colorido é ilustrativo; não constitui uma propriedade medida do líquido.

```bash
bash scripts/run.sh render --config config/visual/liquid.toml --at 0.12 --no-optics --output output/previews/meu-disparo.png
bash scripts/run.sh desktop --config config/visual/liquid.toml --fluid-view --time-scale 0.1 --no-optics
```

A CLI arredonda o tempo solicitado para ticks completos: os quadros registrados correspondem a aproximadamente `0,116667 s` e `0,158333 s`. Em ambos, o núcleo registrou **um disparo**, com aproximadamente 105 mL restantes de 120 mL. O efeito emitiu 384 partículas, sem debitar fluido adicional. O estado do núcleo já era `OPENING`; a chegada/deformação da cauda visual não redefine esse instante de impacto.

![Dose chegando à parede em câmera macro](imagens/fluido-disparo.png)

![Gotas e respingos visuais após a chegada à parede](imagens/fluido-impacto.png)

[Registro do primeiro quadro](pesquisa/fluidos/device-shot.json), [segundo quadro](pesquisa/fluidos/device-impact.json), [configuração preservada](pesquisa/fluidos/inspection-config.toml), [configuração principal validada](pesquisa/fluidos/default-config-check.json) e [opções desktop](pesquisa/fluidos/desktop-help.txt). A janela foi compilada e suas opções conferidas; a sessão interativa e o aparelho não foram homologados nesta entrega.

## Limites e continuidade

O solver e o surfacing executam na CPU; wgpu continua apresentando a textura. Não há compute shader, promessa de tempo real no alvo, cáusticas, espuma física, múltiplas interfaces refrativas ou materiais medidos. O líquido é um modelo visual com restrições aproximadas, não um solver hidrodinâmico calibrado para o fluido não newtoniano do projeto.

A emissão, a resposta de gotas, o material e a câmera podem ser refinados visualmente sem alterar o modelo de impacto validado. Transferir o solver/surfacing para GPU deve preservar esta referência e ser motivado por profiling. Validar ruptura de jato, viscosidade física, tensão superficial e influência da temperatura exige observações reais; a medição no aparelho continua para a etapa final.

Consulte [manual e contratos](renderizacao-fluidos.md) e [correspondência matemática](calculos-implementados.md).
