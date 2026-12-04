# Resultado de navegação e par de portais — 0.6.0

A entrega inicia entrada/saída conectadas, destino geodésico opcional, orçamento pré-disparo e energia depositada no fluido. O [manual](navegacao-e-portais.md) define as hipóteses e separa geodesia/geometria dos parâmetros fictícios de energia e curvatura.

![Carga e visão da sala de saída](imagens/rede-portais.gif)

A sequência GPU tem 45 quadros nativos 960×640, com tempos de 0 a 3,925 s. O GIF reduz para 720×480 e usa amostragem variável, destacando disparo e abertura. Todos os quadros foram renderizados duas vezes no mesmo estado, com pixels idênticos. O ambiente visto dentro da abertura é uma sala procedural relativa à saída, com direção e perspectiva transformadas; não é imagem geográfica ou uma câmera real remota.

![Entrada mostrando a saída procedural](imagens/rede-estavel.png)

## Planejamento observado

| Destino sintético | Corda emissor→saída | Energia no campo | Plano |
|---|---:|---:|---|
| ALPHA, posição local | 20 m | 1.268.806,17 J | Permitido |
| BETA, WGS84 | 156,9035 m | 1.270.175,21 J | Permitido |
| GAMMA, posição local | 26,9258 m | 1.268.875,43 J | Bloqueado: âncora não confirmada |

Nos dois planos permitidos, o mínimo legado de 10 MJ ainda domina a carga requerida, resultando em 2 s a 5 MW líquidos. A energia bruta transferida muda com a distância, mesmo quando esse mínimo mantém a carga igual. Esses custos dependem dos coeficientes fictícios do perfil; não constituem uma medição ou cálculo de formação de um wormhole.

ALPHA deposita 1.268.806,17 J no campo, em dois canais positivos de 634.403,09 J. Com eficiência 0,8, retira 1.586.007,71 J do reservatório para essa transferência e registra 317.201,54 J de perdas. A energia específica é aproximadamente 70,4892 MJ/kg, e o ganho visual do campo é cerca de 0,704892 para a referência configurada de 100 MJ/kg.

## Ciclo e conservação no modelo

Executamos 70 s simulados / 16.800 ticks, com a física e política do perfil. Para esse ensaio separado, desativamos apenas as partículas visuais para reduzir o custo de exportação. A dose efetiva, o plano e o ciclo permanecem ativos.

O impacto acontece após cerca de 0,1023895 s de voo; a entrada é vinculada à saída de ALPHA. O par abre, mantém-se pelo tempo configurado e fecha; o estado final é Idle, sem par ativo. Há 15 eventos, uma dose consumida e uma ligação do par. O campo termina com armazenamento zero e 1.268.806,17 J transferidos ao acumulador de calor. O reservatório conserva aproximadamente 108.173,77 J. O replay reproduziu estado/eventos dentro da comparação numérica declarada pelo motor.

O ledger é do campo; gastos de disparo, abertura e manutenção são debitados separadamente. Calor não altera o clima ou a temperatura do líquido. A simulação não cria energia ao cancelar campos.

## Verificações executadas

| Verificação | Resultado |
|---|---|
| Formatação / Clippy | Aprovados, warnings como erros |
| Testes automáticos | **55 aprovados** |
| Testes gráficos explícitos | **3 aprovados** em Vulkan por software |
| Geodesia | Equador, polo, altitude e corda antipodal contra referências conhecidas |
| Bocas | Ida/volta, norma, orientação espacial e ciclo conjunto |
| Energia | Soma dos canais, perdas, carga, orçamento de manutenção e liberação final |
| Recusas | Âncora, folga de saída, fase/desequilíbrio, capacidade e energia específica sem consumir dose/carga |
| GPU | Visão conectada diferente do atlas, dependente da orientação da saída e congelada em pausa |
| Exportação/replay | Ciclo de 70 s e replay aprovado |
| Build / Rustdoc | Workspace 0.6.0 compilado offline e documentado |

O adaptador é llvmpipe, Vulkan por software, Mesa 25.3.6 / LLVM 21.1.8. Os testes gráficos serializam seus contextos como na versão anterior. Não abrimos janela, medimos FPS de GPU física ou homologamos o aparelho.

## Reproduzir

```bash
bash scripts/run.sh plan --config config/network/demo.toml --destination 0
bash scripts/run.sh desktop --config config/network/demo.toml --backend vulkan
bash scripts/check.sh --offline
bash scripts/cargo.sh test --locked --offline -p portal-desktop -- --ignored
```

Evidências: [plano ALPHA](pesquisa/rede/plano-alpha.json), [BETA](pesquisa/rede/plano-beta.json), [GAMMA](pesquisa/rede/plano-gamma.json), [quadros GPU](pesquisa/rede/gpu-report.json), [resumo do ciclo](pesquisa/rede/ciclo-summary.json), [eventos](pesquisa/rede/ciclo-events.jsonl), [manifesto](pesquisa/rede/ciclo-manifest.json), [replay](pesquisa/rede/replay.txt), [checks](pesquisa/rede/checks.txt), [Clippy final](pesquisa/rede/clippy-final.txt), [testes gráficos](pesquisa/rede/testes-graficos.txt), [build](pesquisa/rede/build.txt), [Rustdoc](pesquisa/rede/rustdoc.txt), [GIF](pesquisa/rede/animation.json) e [verificação documental](pesquisa/rede/docs-verification.json).

Foram acrescentadas as famílias MathML 41–43; o catálogo atual tem 43 famílias. O uniforme gráfico passa a 1392 bytes, com quatro `vec4` adicionais sobre 0.5.0. Não foram adicionadas texturas, dependências, passos de compute ou sensores.

A transformação bidirecional está disponível no domínio; câmera móvel atravessando, teletransporte automático de corpos, recursão óptica e visualização livre junto à saída continuam fora desta etapa. A política energética é declaradamente fictícia; criação física de um túnel, controle real de campos e dados GPS medidos não foram demonstrados. A integração e medição no aparelho permanecem para a última etapa.
