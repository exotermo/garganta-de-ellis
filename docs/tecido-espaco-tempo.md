# Tecido do espaço-tempo (0.9.0, Terra em 0.9.1)

É uma página web que acompanha a simulação ao vivo. Ela mostra o "tecido" do espaço-tempo com as equações de Einstein aplicadas ao estado atual:

- a **Terra**, a fonte que domina tudo: o poço do planeta, a curvatura da esfera sob a cena, os relógios contra o infinito e a diferença de potencial entre as bocas;
- os poços de gravidade das massas da cena: corpo, arma e dose do disparo;
- a garganta de Ellis que cada boca do portal exigiria.

A física está no núcleo ([família 50](matematica/50-tecido-espaco-tempo/README.md)). A página só desenha.

## Uso

```bash
# Janela + página ao vivo em http://127.0.0.1:8787/
bash scripts/run.sh desktop --config config/handheld/co2.toml --mouse-controls --backend vulkan --spacetime-web

# Outra porta, ou acesso pelo celular na mesma rede confiável
bash scripts/run.sh desktop --config config/network/traversal.toml --spacetime-web 0.0.0.0:8787
```

O desktop imprime o endereço ao abrir. Abra-o no navegador, ao lado da janela.

- A página recebe o estado 10 vezes por segundo, por Server-Sent Events (`/events`), e mostra **ao vivo** no topo.
- O estado atual em JSON fica em `/state.json`.
- A página é só de leitura: não envia comandos.
- Por padrão, o servidor escuta apenas em `127.0.0.1`. Use `0.0.0.0` só em rede confiável, porque não há senha.

Sem janela, a CLI calcula um instante e grava a página com esse estado embutido. Esse arquivo abre direto no navegador, sem servidor:

```bash
bash scripts/run.sh spacetime --config config/network/traversal.toml --at 6 --html output/tecido.html
```

`--at` é o tempo simulado, com o disparo no tick zero, como em `render`. O JSON vai para a saída padrão.

## O que a página mostra

| Parte | Conteúdo |
|---|---|
| Superfície | O chão visto em perspectiva (64×64 células), com a parede, as bocas e as fontes. Arraste para girar, use a roda ou a pinça para aproximar. **Planta** mostra de cima, **Recentrar** volta |
| Azul | Bacia da Terra no chão do mapa. O chão plano se afasta da esfera longe da origem, e a curvatura no mapa é ~48 000 vezes o poço do corpo. Profundidade linear e ilustrativa |
| Ciano | Poço do potencial `Φ/c²` das massas, em escala logarítmica de 1,5 década abaixo do poço mais forte (valores reais ~10⁻²⁵) |
| Magenta | Funil de Ellis de cada boca aberta, em metros reais, e o tubo tracejado que liga as duas bocas |
| Zoom do disparo | Quadrado de 1 m com o poço só da dose em voo, com a seta da velocidade, ou da arma com a carga, antes do tiro. Escala linear própria |
| Terra | Gráfico de `Φ/c²` do centro a 5 raios, com a cena, a ISS e o GPS. Também: `r_s=8,87 mm`, rotação, relógio contra o infinito (−22 ms/ano), queda newtoniana da dose, correção pós-newtoniana (~10⁻¹⁰ m) e queda da luz do telêmetro (~10⁻¹⁵ m) |
| Massas reais | Massa com `E/c²`, raio de Schwarzschild, `Φ/c²` na superfície, desvio de luz rasante e velocidade |
| Relógios | `g/c²` e olhos × pés. Cada fonte contra um relógio no chão (ns/ano) e contra um relógio distante (ms/ano), com Terra e rotação |
| Garganta | As bocas no poço da Terra: `ΔΦ/c²`, deriva entre os relógios das bocas e energia `m·ΔΦ` para o corpo e a dose atravessarem. Raio `b`, densidade de energia negativa, pressões, condição de energia nula violada, energia total exigida (≈1 Júpiter para `b=0,95 m`) e a fração que o campo fictício do projeto representa (~10⁻³⁹) |

As caixas de seleção ligam e desligam cada camada.

## Como ler os números

- **A Terra domina.** A dose cai porque o tempo passa mais devagar perto da Terra. No limite de campo fraco, isso é exatamente a gravidade que a balística integra. As correções relativísticas que a balística não inclui são da ordem de 10⁻¹⁰ m num disparo de 4 m, por isso a trajetória do núcleo não muda. Elas aparecem no painel.
- **O portal atravessa o poço da Terra.** Cada boca está numa altura diferente do poço, e mesmo na mesma altura a curvatura da esfera separa bocas distantes. O portal teria de absorver ou fornecer `m·ΔΦ`, e os relógios das bocas se afastam com o tempo. O simulador ainda não cobra essa energia na travessia.

- **O disparo deforma o espaço-tempo, mas muito pouco.** A dose de 18 g, mesmo com os megajoules fictícios convertidos em massa, tem `Φ/c²≈−9×10⁻²⁸`. Isso é ~290 vezes mais raso que o poço do corpo. O efeito mensurável do disparo é outro: a dose a 40 m/s tem o relógio atrasado em ~9×10⁻¹⁵ pela velocidade (relatividade especial).
- **A gravidade da Terra domina os relógios.** Subir 1 m adianta um relógio em 1,09×10⁻¹⁶. É pequeno, mas já se mede em laboratório.
- **O portal exige outra escala.** Para uma garganta de 0,95 m, as equações de Einstein exigem densidade de energia **negativa** de −5×10⁴² J/m³, e a integral chega a −1,8×10⁴⁴ J. O campo do projeto é positivo e de megajoules. A página mostra essa distância em vez de escondê-la.
- **A distorção da janela é outra coisa.** A distorção vista no desktop ([fenda](matematica/39-campo-distorcao/README.md)) é artística. O que é óptica de Ellis é o céu dentro do portal ([família 15](matematica/15-geodesicas-nulas/README.md)), com a mesma métrica desta página.

## Arquitetura

| Camada | Arquivo | Papel |
|---|---|---|
| Núcleo | `crates/portal-core/src/spacetime.rs` | `view(config, snapshot, player)`: fontes, gargantas, Terra, mapa de 64×64 e zoom de 32×32. É puro e determinístico, sem relógio de parede |
| Página | `crates/portal-render/src/spacetime.html`, `spacetime_page.rs` | HTML único, sem bibliotecas externas, com estado inicial embutido. Funciona offline e por arquivo |
| Servidor | `crates/portal-desktop/src/spacetime_web.rs` | `std::net`, uma thread por página, rotas `/`, `/state.json` e `/events`. Nenhuma dependência nova |
| Desktop | `crates/portal-desktop/src/main.rs` | `--spacetime-web [ADDR]`. Publica a 10 Hz com a configuração base, para o mapa não se mover com a arma |
| CLI | `crates/portal-cli/src/main.rs` | `spacetime --at --html` |

## Limites

- A Terra é uma esfera uniforme, sem achatamento, marés ou interior real. A balística padrão usa `g` uniforme; `gravity_model="central"` usa o mesmo centro desta página.
- Relatividade geral linearizada e esferas uniformes. Não há ondas gravitacionais, gravitomagnetismo nem propagação com a velocidade da luz: cada estado é um retrato instantâneo.
- A garganta é o Ellis estático e esférico. A elipse, a parede, a formação e o colapso não são resolvidos pelas equações de Einstein, e a densidade negativa não existe na simulação.
- Os poços em ciano e o zoom têm profundidade ilustrativa. Os números do painel são os valores calculados.
- A página ao vivo foi conferida em Firefox sem janela, conectada ao servidor Rust real que publicava estados alternados por um teste temporário: o indicador mostrou "ao vivo" e as capturas mudaram de estado. O protocolo HTTP/SSE também tem teste automático. Não houve teste com a janela do desktop aberta, por RDP ou pelo celular.
