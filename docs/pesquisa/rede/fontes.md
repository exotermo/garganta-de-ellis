# Fontes e hipóteses — navegação e energia

Consulta em 2026-10-16. A entrega mantém as dependências e os drivers existentes.

| Fonte primária | Informação aplicada |
|---|---|
| [NGA — WGS84](https://earth-info.nga.mil/index.php?action=wgs84&dir=wgs84) | Semieixo de 6.378.137 m e achatamento inverso 298,257223563 |
| [ESA/Navipedia — coordenadas elipsoidais e cartesianas](https://gssc.esa.int/navipedia/index.php/Ellipsoidal_and_Cartesian_Coordinates_Conversion) | Conversão de latitude/longitude/altura elipsoidal para ECEF |
| [ESA/Navipedia — ECEF e ENU](https://gssc.esa.int/navipedia/index.php/Transformations_between_ECEF_and_ENU_coordinates) | Base ortonormal local; o motor reordena E/N/U para E/U/N |
| [James et al., Visualizing Interstellar's Wormhole](https://arxiv.org/html/1502.03809v1) | Limites de modelos de wormholes, geometria hipotética e separação entre escolha de métrica e mecanismo físico de criação |

A rotação que identifica as bocas é uma escolha geométrica própria, com inversa e invariantes conferidos em testes. A política de energia, os limiares de fase e o ganho de distorção por J/kg são hipóteses próprias, não resultados dos artigos citados. O custo de formação de um wormhole não foi deduzido de área/distância.

O ledger usa energias positivas por canal e conserva sua soma no modelo. Fase oposta não é energia negativa relativística; o código não resolve interferência eletromagnética, campos quânticos ou aniquilação de matéria. Conversão e calor são contabilidade, sem solver térmico ou medições.

As coordenadas do perfil são sintéticas. Não houve consulta à localização do usuário, conexão com satélites, validação de terreno remoto ou comando para hardware. Medições no aparelho permanecem adiadas.
