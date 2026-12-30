# Som sintetizado (0.11.0)

Todos os sons do desktop são gerados no código, sem arquivos de áudio. A matemática da espacialização e os critérios de cada som estão na [família 56](matematica/56-som-sintetizado/README.md).

## Uso

```bash
bash scripts/run.sh desktop --config config/handheld/co2.toml --mouse-controls --backend vulkan
bash scripts/run.sh desktop ... --volume 0.5     # volume geral de 0 a 1 (padrão 0,8)
bash scripts/run.sh desktop ... --mute           # sem som
```

Ao abrir, a janela informa o dispositivo, por exemplo `Som: 48000 Hz, 2 canais, f32`. Se não houver saída de áudio (como numa sessão RDP sem redirecionamento de som), ela avisa `sem som (...); seguindo em silêncio` e continua normalmente.

Na pausa (`P`) ou com a janela fora de foco, o som cai para 25 % (−12 dB) em cerca de 0,3 s. O ambiente continua audível.

### Gravar sem placa de som

Os modos sem janela gravam o som num WAV estéreo de 16 bits a 48 kHz:

```bash
bash scripts/run.sh desktop --config config/handheld/co2.toml --gpu-demo --backend vulkan --output output/demo --audio-out output/demo.wav
bash scripts/run.sh desktop --config config/network/traversal.toml --walk-demo --backend vulkan --output output/walk --audio-out output/walk.wav
```

No `--walk-demo`, o ouvinte é a câmera do corpo, e o WAV inclui passos e passagens.

## O que se ouve

| Grupo | Sons |
|---|---|
| Arma | gatilho, estalo da válvula, chiado do CO₂ (dura mais com mais gás), regulador recarregando, mola, bipes de pronto e de cápsula baixa, recusa |
| Líquido | assobio em voo (frequência de Strouhal, ~856 Hz no perfil CO₂), impacto pela energia cinética, respingo granular pela contagem de gotas |
| Portal | subida de carga, varredura da abertura, zumbido estável, colapso, passagem |
| Ambiente | ruído de sala, vento pelo clima (com rajadas), chuva quando há precipitação, passos e pouso |

Cada som pontual sai do lugar onde acontece:

- o pan estéreo segue a direção;
- o nível cai com `1/r`;
- o som chega depois de `r/c`, com `c` pela temperatura do ar;
- fontes distantes perdem agudos.

Os sons da arma e do corpo saem na posição do ouvinte.

## Instalação

O cpal usa o ALSA no Linux. Para compilar, instale os cabeçalhos: `sudo dnf install alsa-lib-devel` (Fedora) ou `sudo apt install libasound2-dev` (Debian/Ubuntu). No Windows, ele usa o WASAPI, sem pacote extra.

## Limites

- Os timbres são artísticos e não foram comparados com gravações. A medição de nível sonoro fica para a homologação final.
- Não há reverberação, oclusão por paredes, Doppler nem áudio binaural (HRTF).
- O teste `the_default_device_drains_the_queue_at_volume_zero` (ignorado) só abre o dispositivo padrão com volume zero e confere que o callback consome as amostras. Ouvir o resultado fica com o usuário.
