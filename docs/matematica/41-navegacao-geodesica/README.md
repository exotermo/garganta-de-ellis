# 41 — Coordenadas WGS84 e separação entre âncoras

**Categoria:** Geodesia do elipsoide e mudança de coordenadas. [MathML](equacoes.mml) · [visualizar](../index.xhtml#41-navegacao-geodesica).

φ e λ são latitude/longitude geodésicas em radianos; a API recebe graus. h é altitude elipsoidal, em metros. O elipsoide WGS84 usa a=6.378.137 m e 1/f=298,257223563. `Δp=ECEF_destino−ECEF_origem` usa metros; o índice zero indica a origem fixa.

Projetamos nos eixos ortonormais E/U/N: X=leste, Y=cima, Z=norte. É a ordem dos eixos escolhida para manter Y vertical no cenário; a base fica fixa na origem. A norma da diferença é uma corda tridimensional. Não é a menor distância pela superfície, uma rota GPS ou o comprimento de um túnel. A orientação da boca é fornecida separadamente no mesmo referencial.

Exemplos independentes: latitude/longitude zero e altitude zero dão ECEF=(a;0;0). Um destino no equador a longitude 90° dá local=(a;−a;0) na origem zero. Pontos antipodais no equador separam-se por 2a=12.756.274 m. O polo usa z≈6.356.752,314245 m.

Fontes primárias: [NGA WGS84](https://earth-info.nga.mil/index.php?action=wgs84&dir=wgs84), [ESA conversão elipsoidal/ECEF](https://gssc.esa.int/navipedia/index.php/Ellipsoidal_and_Cartesian_Coordinates_Conversion) e [base ENU](https://gssc.esa.int/navipedia/index.php/Transformations_between_ECEF_and_ENU_coordinates). Não há sensor, geóide ou precisão experimental nesta implementação.

Código: [geodesy.rs](../../../crates/portal-core/src/geodesy.rs). Verificação: [eixos conhecidos, polo, altitude e corda](../../../crates/portal-core/tests/network.rs).

