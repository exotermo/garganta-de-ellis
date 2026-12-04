# Dados de calibração

[examples/synthetic.json](examples/synthetic.json) é um conjunto **sintético**, produzido pelo comando Rust `calibration-demo`. Contém quatro disparos de ajuste e dois de validação. São dez posições por disparo, geradas pelo mesmo modelo de voo livre do motor com passo pela metade e perturbações determinísticas de até 1 mm em cada coordenada. A escala `sigma_m = 0.002` é ilustrativa e não é uma incerteza medida.

[examples/synthetic-truth.toml](examples/synthetic-truth.toml) registra a configuração usada para gerar as trajetórias: velocidade de 46 m/s, `C_d = 0.68`, dose média de 18 mL. As observações sintéticas de volume têm desvios determinísticos em torno dessa média. O otimizador recebe apenas as observações e a configuração base, sem ler a verdade sintética.

```bash
bash scripts/run.sh calibrate --data calibration/examples/synthetic.json --output output/calibration/example
```

Não existem observações experimentais neste diretório. A coleta no aparelho foi adiada para a última etapa. Para preparar um conjunto real, siga [contrato, condições, unidades e divisão por disparo](../docs/calibracao.md). Use `origin: experimental` somente para observações reais, com procedência e condições registradas. Não reutilize o exemplo como se fosse evidência experimental.

Resultados de cada execução vão para uma pasta nova em `output/calibration/`, ignorada pelo Git. As evidências selecionadas desta entrega ficam em [docs/pesquisa/calibracao](../docs/pesquisa/calibracao/summary.json).
