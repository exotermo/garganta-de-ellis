#!/usr/bin/env python3
"""Documentation verifier for garganta-de-ellis (portal-sim).

Checks every Markdown file of the repository (local links and #anchors), the MathML
families against docs/matematica/index.xhtml, and the numeric examples quoted in the
family READMEs. It only reads the tree: the JSON report goes to stdout, or to --output.

Historical copies in docs/pesquisa/*/verify-docs.py belong to their deliveries and
write into their own folders; do not run them to verify the current tree.
Optional development tool: the engine itself has no Python runtime.
"""
from pathlib import Path
from urllib.parse import urlsplit, unquote
import xml.etree.ElementTree as ET
import argparse, math, re, json, sys, unicodedata

parser = argparse.ArgumentParser(description=__doc__.split('\n')[0])
parser.add_argument('--output', type=Path, help='also write the JSON report to this file')
args = parser.parse_args()

root = Path(__file__).resolve().parent.parent
base = root / 'docs'
ns = 'http://www.w3.org/1998/Math/MathML'
html = 'http://www.w3.org/1999/xhtml'
errors = []
links = 0
SKIP = {'target', '.tools', 'output', '.git', 'src'}


def slug(heading):
    """GitHub heading anchor: lowercase, drop punctuation, spaces to hyphens."""
    text = re.sub(r'`([^`]*)`', r'\1', heading.strip()).lower()
    kept = ''.join(ch for ch in text if ch in ' -_' or unicodedata.category(ch)[0] in 'LN')
    return kept.replace(' ', '-')


def anchors(path, cache={}):
    if path not in cache:
        seen, found, fence = {}, set(), False
        for line in path.read_text().splitlines():
            if line.startswith('```'):
                fence = not fence
            if fence:
                continue
            m = re.match(r'#{1,6}\s+(.*?)\s*#*\s*$', line)
            if m:
                s = slug(m.group(1))
                n = seen.get(s, 0)
                seen[s] = n + 1
                found.add(s if n == 0 else f'{s}-{n}')
        cache[path] = found
    return cache[path]


mds = sorted(p for p in root.rglob('*.md') if not SKIP & set(p.relative_to(root).parts))
for p in mds:
    text = p.read_text()
    for line in text.splitlines():
        if line.rstrip() != line:
            errors.append(f'{p.relative_to(root)}: trailing whitespace')
    for target in re.findall(r'\[[^\]]*\]\(([^\s)]+)\)', text):
        parts = urlsplit(target.strip('<>'))
        if parts.scheme or parts.netloc:
            continue
        links += 1
        dest = (p.parent / unquote(parts.path)).resolve() if parts.path else p
        if not dest.exists():
            errors.append(f'{p.relative_to(root)}: missing {target}')
            continue
        if parts.fragment and dest.suffix == '.xhtml':
            if not any(e.get('id') == parts.fragment for e in ET.parse(dest).iter()):
                errors.append(f'{p.relative_to(root)}: missing anchor {target}')
        if parts.fragment and dest.suffix == '.md' and unquote(parts.fragment) not in anchors(dest):
            errors.append(f'{p.relative_to(root)}: missing anchor {target}')

folders = sorted(p for p in (base / 'matematica').iterdir() if p.is_dir())
allowed = {'math', 'semantics', 'annotation', 'mtable', 'mtr', 'mtd', 'mrow', 'mi', 'mn', 'mo',
           'mfrac', 'msup', 'msub', 'msqrt', 'mroot', 'mover'}
arity = {'mfrac': 2, 'msup': 2, 'msub': 2, 'mroot': 2, 'mover': 2}
rows = 0


def signature(e):
    return e.tag, tuple(sorted(e.attrib.items())), (e.text or '').strip(), tuple(signature(c) for c in e)


viewer = ET.parse(base / 'matematica/index.xhtml')
sections = {e.get('id'): e for e in viewer.iter('{' + html + '}section')}
if set(sections) != {f.name for f in folders}:
    errors.append(f'viewer sections {sorted(set(sections) ^ {f.name for f in folders})} do not match the folders')
for folder in folders:
    path = folder / 'equacoes.mml'
    node = ET.parse(path).getroot()
    if not (node.tag == '{' + ns + '}math' and node.get('alttext')):
        errors.append(f'{path}: root must be <math> with alttext')
    if not (folder / 'README.md').is_file():
        errors.append(f'{folder}: missing README.md')
    if not any(e.tag == '{' + ns + '}annotation' for e in node.iter()):
        errors.append(f'{path}: missing text annotation')
    for e in node.iter():
        tag = e.tag.removeprefix('{' + ns + '}')
        if not e.tag.startswith('{' + ns + '}') or tag not in allowed:
            errors.append(f'{path}: tag {tag} not allowed')
        if tag in arity and len(e) != arity[tag]:
            errors.append(f'{path}: {tag} needs {arity[tag]} children')
        if tag in {'mi', 'mn', 'mo', 'annotation'} and (len(e) or not e.text):
            errors.append(f'{path}: empty or nested {tag}')
        if tag == 'mtr':
            rows += 1
    embedded = list(sections[folder.name].iter('{' + ns + '}math')) if folder.name in sections else []
    if len(embedded) != 1 or signature(embedded[0]) != signature(node):
        errors.append(f'{folder.name}: viewer MathML differs from equacoes.mml')
for e in viewer.iter():
    target = e.get('href')
    if not target:
        continue
    parts = urlsplit(target)
    if parts.scheme or parts.netloc:
        continue
    links += 1
    dest = (base / 'matematica' / unquote(parts.path)).resolve() if parts.path else base / 'matematica/index.xhtml'
    if not dest.exists():
        errors.append(f'XHTML: missing {target}')
    elif parts.fragment and not any(x.get('id') == parts.fragment for x in ET.parse(dest).iter()):
        errors.append(f'XHTML: missing anchor {target}')

# Numeric examples quoted in the family READMEs. Relative tolerance only: values reach
# 1e-39, and an absolute tolerance would let them pass unchecked.
checks = {}


def check_rel(name, value, expected, rel=1e-9):
    passed = math.isclose(value, expected, rel_tol=rel, abs_tol=1e-12 if expected == 0 else 0.0)
    checks[name] = {'value': value, 'expected': expected, 'passed': passed}
    if not passed:
        errors.append(name)


check = check_rel

check('standardized_residual',(1.003-1)/.002,1.5)
check('least_squares_cost',.5*1.5**2,1.125)
check('huber_cost',1.5*(3-.75),3.375)
check('huber_weight',1.5/3,.5)
check('lm_scalar_step',-8/16.016,-.4995004995004995)
check('normalized_speed',45/199,.22613065326633167)
volumes=[17.97,18.01,18.02,18];mean=sum(volumes)/len(volumes)
check('fit_volume_mean_ml',mean,18)
check('fit_volume_std_ml',math.sqrt(sum((v-mean)**2 for v in volumes)/(len(volumes)-1)),.021602468994692866)
check('validation_volume_rmse_ml',math.sqrt(sum((v-mean)**2 for v in [17.98,18.02])/2),.02)
check('position_rmse_m',math.sqrt((.005**2+.012**2)/2),.00919238815542512)
check('mean_error_m',(.005+.012)/2,.0085)
check('jacobian_condition',math.sqrt(4/1),2)
check('saturation_20C_pa',611.2*math.exp(17.62*20/(243.12+20)),2332.5960220978072)
check('dry_air_density_0C',101325/(287.05*273.15),1.2922836699440552)
e=.5*611.2*math.exp(17.62*20/(243.12+20))
check('moist_air_density_20C',(101325-e)/(287.05*293.15)+e/(461.5*293.15),1.1988791600899473)
check('gust_quarter_period_m_s',8*math.sin(2*math.pi*.5/2),8)
check('gust_three_quarter_period_m_s',8*math.sin(2*math.pi*1.5/2),-8)
check('steps_per_2s_gust',2/(1/240),480)
check('conservative_wind_limit_m_s',8+12,20)
check('device_particle_volume_m3',15e-6/256,5.859375e-8)
check('demo_nominal_volume_m3',512*.018**3,.002985984)
check('particle_collision_radius_m',.018*.48,.00864)
check('symmetric_center_displacement_m',.3/480,.000625)
check('dielectric_fresnel_normal',((1.333-1)/(1.333+1))**2,.020373187841971414)
check('beer_lambert_1m',math.exp(-2),.1353352832366127)
check('sphere_front_depth_m',2-.02,1.98)
h=.03;steps=2000;dr=h/steps
integral=0.0
for k in range(steps+1):
 r=k*dr;kernel=315/(64*math.pi*h**9)*(h*h-r*r)**3
 weight=1 if k in [0,steps] else (4 if k%2 else 2)
 integral+=weight*4*math.pi*r*r*kernel
check('poly6_radial_normalization',integral*dr/3,1.0)
check('gpu_front_depth_m',4-.01,3.99)
check('gpu_half_depth_spacing_m',2**(2-10),.00390625)
check('portal_linear_scale_quarter_aperture',math.sqrt(.25),.5)
check('impact_pulse_radius_0_2s_m',2.8*.2,.56)
check('impact_pulse_decay_0_2s',math.exp(-9*.2),.16529888822158653)
check('charge_phase_speed_half',2+9*.5,6.5)
check('charge_emission_half',.08+3*.5,1.58)
check('bloom_red',4*(4-1)/4,3)
check('bloom_green',2*(4-1)/4,1.5)
check('bloom_blue',.5*(4-1)/4,.375)
check('gpu_tone_linear',3/(1+3),.75)
check('gpu_texture_bytes_960x640',76*960*640,46694400)
check('gpu_texture_MiB_960x640',76*960*640/(1024**2),44.53125)
check('gpu_uniform_bytes',89*16,1424)
check('gpu_instance_bytes_384',32*384,12288)
check('rift_reference_potential',.1*math.log(5)*(.75**3),.06789816193081362)
check('rift_reference_gradient',.2*(.75**3/1.25-3*.75**2*math.log(5)/4),-.0682963238616272)
check('rift_slit_midpoint',.08+(1-.08)*(.5**2)*(3-2*.5),.54)
check('rift_slit_midpoint_aperture',.04+.81*.5,.445)
check('rift_uniform_vectors',19+64,83)
check('WGS84_polar_radius_m',6378137*(1-1/298.257223563),6356752.314245179)
check('WGS84_antipodal_chord_m',2*6378137,12756274)
check('field_gross_MJ',1/.8,1.25)
check('field_loss_MJ',1/.8-1,.25)
check('field_specific_J_kg',1e6/.018,55555555.55555556)
check('field_visual_gain',1e6/.018/1e8,.5555555555555556)
check('phase_energy_sum_J',.5*1e6+(1-.5)*1e6,1e6)
check('phase_balanced_error',abs(2*.5-1),0)
check('gpu_uniform_vectors_v060',23+64,87)
check('human_aperture_clearance',(.222/.7)**2+((abs(.875-1.24939212427)+.877)/1.4)**2,.8995501268800935)
check('human_small_portal_rejected',(.222/.45)**2+((abs(.875-1.24939212427)+.877)/.95)**2,1.9785381641323294)
check('human_acceleration_tick_m_s',10/240,.041666666666666664)
check('human_walk_step_m',3/240,.0125)
check('human_kinetic_J',.5*75*1.5**2,84.375)
check('human_crossing_fraction',.1/(.1-(-.1)),.5)
check('human_mapped_foot_z_m',20+(4.01-4)+.002,20.012)
check('gpu_uniform_vectors_v070',25+64,89)
import math as _m
_Tc,_pc,_R=304.1282,7.3773e6,188.924
def _psat(T):
    t=1-T/_Tc;return _pc*_m.exp(_Tc/T*(-7.0602087*t+1.9391218*t**1.5-1.6463597*t**2-3.2995634*t**4))
check('co2_psat_20C_Pa',_psat(293.15),5729194.424293769)
check('co2_psat_0C_Pa',_psat(273.15),3485028.3474107985)
check('co2_liquid_threshold_g',_psat(293.15)*16e-6/(_R*293.15)*1e3,1.6551467767245882)
check('co2_muzzle_speed_m_s',.95*_m.sqrt(2e6/1200),38.78358759406699)
check('co2_kinetic_J',.5*.018*(.95*_m.sqrt(2e6/1200))**2,13.5375)
check('co2_gas_per_shot_kg',1101325*17e-6/(_R*293.15),.000338055019289595)
check('co2_recoil_N_s',.018*.95*_m.sqrt(2e6/1200),.6981045766932057)
check('co2_equalized_0_5g_Pa',.5e-3*_R*293.15/33e-6,839137.4333333332)
check('spring_energy_J',.5*9000*.08**2,28.8)
check('spring_speed_m_s',_m.sqrt(2*.5*28.8/.018),40)
check('handheld_initial_elevation_rad',_m.atan(.5*9.80665*(4/40)**2/4),.012257698551902946)
check('handheld_bearing_deg',_m.degrees(_m.atan2(12,12)),45)
check('handheld_body_center_window_m',1.4*_m.sqrt(1-(.222/.7)**2)-.877,.45072888798880917)
# 0.8.1: boxy device model, top screen mapping and the default grip.
_f=1/_m.tan(_m.radians(30));_D=2*.36/(_f*640*1*.8)
check('screen_pixel_footprint_m',_D,.000811898816047911)
check('screen_texels_per_pixel',_D*300/.074,3.2914816866807204)
check('screen_mip_level',_m.log2(_D*300/.074),1.7187371708360273)
check('screen_onscreen_px',.074/_D,91.14436249606894)
check('screen_axes_orthogonal',.85*.53-.53*.85,0)
check('grip_muzzle_y_m',1.62-.14,1.48)
check('gpu_uniform_vectors_v081',26+64,90)
# Family 50 values reach 1e-39: the absolute tolerance of check() would pass them vacuously,
# so these checks are relative only.
# 0.9.0: spacetime fabric (family 50).
_G=6.67430e-11;_c=299792458.0;_c2=_c*_c
check_rel('st_body_schwarzschild_m',2*_G*75/_c2,1.1139240403677998e-25)
check_rel('st_body_surface_potential',-_G*75/(_c2*.22),-2.531645546290454e-25)
_Rd=(3*15e-6/(4*_m.pi))**(1/3)
check_rel('st_dose_radius_m',_Rd,.015299158709729352)
check_rel('st_dose_field_mass_kg',1615952.1607438878/_c2,1.7979892622316527e-11)
check_rel('st_dose_surface_potential',-_G*(.018+1615952.1607438878/_c2)/(_c2*_Rd),-8.737139571775985e-28)
check_rel('st_dose_kinetic_rate',-39.57**2/(2*_c2),-8.710853283764548e-15)
check_rel('st_earth_potential',-_G*5.9722e24/(_c2*6.371e6),-6.961311310505493e-10)
check_rel('st_rate_per_metre',9.80665/_c2,1.0911369672198217e-16)
check_rel('st_eye_ns_per_year',9.80665*1.62/_c2*365.25*86400*1e9,5.578253560991271)
check('st_throat_density_J_m3',-_c**4/(8*_m.pi*_G*.95**2),-5.3356829769777547e+42)
check('st_throat_energy_J',-_m.pi*_c**4*.95/(2*_G),-1.806011745198262e+44)
check('st_throat_energy_over_Estar',(-_m.pi*_c**4*.95/(2*_G))/(.95*_c**4/_G),-_m.pi/2)
check_rel('st_throat_jupiters',_m.pi*_c2*.95/(2*_G)/1.89813e27,1.0586519730094037)
check_rel('st_embedding_depth_m',.95*_m.acosh(4),1.9602652154507823)
check_rel('st_budget_fraction',1615952.1607438878/(_m.pi*_c**4*.95/(2*_G)),8.947628192564662e-39)
check_rel('st_embedding_slope_2b',.95/_m.sqrt((2*.95)**2-.95**2),1/_m.sqrt(3))
# 0.9.1: Earth in the spacetime fabric.
_M=5.9722e24;_R=6.371e6
check_rel('earth_schwarzschild_mm',2*_G*_M/_c2*1e3,8.8701028718461)
check_rel('earth_centre_potential',-1.5*_G*_M/(_c2*_R),-1.044196696575824e-09)
check_rel('earth_iss_potential',-_G*_M/(_c2*(_R+408e3)),-6.542338746014234e-10)
check_rel('earth_gps_potential',-_G*_M/(_c2*26.56e6),-1.669823582802353e-10)
check_rel('earth_rotation_equator',-.5*(7.292115e-5*_R)**2/_c2,-1.2007451102817796e-12)
check_rel('earth_clock_ms_per_year',(-_G*_M/(_c2*_R)-.5*(7.292115e-5*_R)**2/_c2)*365.25*86400*1e3,-22.006120415133042)
check_rel('earth_floor_10m',_G*_M*100/(2*_R**3)/_c2,8.575231437136255e-22)
check_rel('earth_pn_relative',4*_G*_M/(_R*_c2)+40**2/_c2,2.784542326603094e-09)
check_rel('earth_pn_shift_m',(4*_G*_M/(_R*_c2)+40**2/_c2)*.5*9.80665*.1**2,1.3653516003591117e-10)
check_rel('earth_light_sag_m',9.80665*16.04/_c2,1.7501836954205937e-15)
check_rel('mouths_alpha_delta',_G*_M*(20**2-4**2)/(2*(_R+1.24939212427)**3)/_c2,3.2928865186764056e-21,1e-6)
check_rel('mouths_alpha_drift_s_day',_G*_M*(20**2-4**2)/(2*(_R+1.24939212427)**3)/_c2*86400,2.8450539521364143e-16,1e-6)
# Mouths at y=1.249 m: r0=R+y. The closed form ignores the 4e-12 m height mismatch.
check_rel('mouths_alpha_body_J',75*_G*_M*(20**2-4**2)/(2*(_R+1.24939212427)**3),.022196241087398025,1e-6)
check_rel('st_body_dose_ratio',(_G*75/(_c2*.22))/(_G*(.018+1615952.1607438878/_c2)/(_c2*_Rd)),289.75679345544097)
# 0.10.0: wetting film (51), CO2 discharge cloud (47) and anchoring near edges (52).
_n,_K,_rho,_g=1.6,.8,1200.,9.80665
_l=(15e-6/384)**(1/3)
check_rel('film_spacing_mm',_l*1e3,3.3930220207436346)
check_rel('film_drainage_cm_s',_n/(2*_n+1)*(_rho*_g/_K)**(1/_n)*_l**((_n+1)/_n)*100,1.4887833512501072)
_v=38.78358759406699;_D=2*(3*15e-6/(4*_m.pi))**(1/3);_mu=_K*(_v/_D)**(_n-1)
_Re=_rho*_v*_D/_mu;_We=_rho*_v**2*_D/.072;_P=_We*_Re**-.4
check_rel('film_dose_viscosity',_mu,58.19159320033856)
check_rel('film_reynolds',_Re,24.47183433764597)
check_rel('film_spread_beta',_Re**.2*_m.sqrt(_P)/(1.24+_m.sqrt(_P)),1.890468085711433)
check_rel('film_spread_cm',_Re**.2*_m.sqrt(_P)/(1.24+_m.sqrt(_P))*_D*100,5.784514255795489)
_dj=2*_m.sqrt(15e-6/(_v*.035*_m.pi));_muj=_K*(_v/_dj)**(_n-1);_Oh=_muj/_m.sqrt(_rho*.072*_dj)
check_rel('jet_ohnesorge',_Oh,360.13469223395197)
check_rel('jet_breakup_km',12*_m.sqrt(_rho*_v**2*_dj/.072)*(1+3*_Oh)*_dj/1e3,14.926418649097523)
_ri=1-(1-.06)/1.333**2
check_rel('wet_internal_reflectance',_ri,.4709855258263178)
check_rel('wet_albedo',.3*(1-.06)*(1-_ri)/(1-.3*_ri),.17372927371686725)
_V=.000338055019289595*188.9*293.15/101325
check_rel('co2_cloud_ml',_V*1e6,184.75348216241095)
check_rel('co2_cloud_r0_cm',(3*_V/(4*_m.pi))**(1/3)*100,3.53319825890158)
check_rel('co2_isentropic_K',293.15*(101325/1101325)**(.29/1.29),171.4533452244146)
check_rel('anchor_edge_ellipse',(.4/.6)**2,4/9)
check_rel('anchor_corner_ellipse',(.65/.6)**2+(1.35/1.3)**2,2.2520134779750167)
# 0.11.0: jet breakup and splash (53), Herschel-Bulkley film and absorption (54), 30 ml CO2 dose (47).
_t,_K,_n,_s,_rg=60.0,6.0,0.45,0.06,1.225
_mu=lambda r: _t/r+_K*r**(_n-1)
_v=38.78358759406699;_d=_m.sqrt(4*30e-6/(_m.pi*_v*0.012))
_oh=_mu(_v/_d)/_m.sqrt(1200*_s*_d)
check_rel('jet_diameter_mm',_d*1e3,9.059434170977881)
check_rel('jet_ohnesorge_hb',_oh,0.09209878083007544)
check_rel('jet_gas_weber',_rg*_v**2*_d/_s,278.21585251810376)
check_rel('jet_critical_weber',12*(1+1.077*_oh**1.6),12.28457920334778)
check_rel('jet_core_m',10*_d*_m.sqrt(1200/_rg),2.835460830672971)
check_rel('spray_half_angle_deg',_m.degrees(_m.atan(4*_m.pi/4.12*_m.sqrt(_rg/1200)*_m.sqrt(3)/6)),1.6114155504069556)
_dp=(6*30e-6/768/_m.pi)**(1/3);_mp=_mu(36/_dp);_We=1200*36**2*_dp/_s;_Re=1200*36*_dp/_mp;_Km=_We**.5*_Re**.25
check_rel('splash_mundo_K',_Km,2587.894178638681)
check_rel('splash_share',0.35*(1-57.7/_Km),0.34219635788561364)
_dg=6**(1/3)*_dp;_md=_mu(36/_dg);_Rd=1200*36*_dg/_md;_P=1200*36**2*_dg/_s*_Rd**-0.4
_b=_Rd**0.2*_m.sqrt(_P)/(1.24+_m.sqrt(_P));_a=_b*_dg/2/_m.sqrt(6)
check_rel('spread_beta_hb',_b,5.3483704025911205)
check_rel('spread_patch_mm',_a*1e3,8.351287025056917)
_h=2*30e-6/768/(_m.pi*_a*_a)
for _ in range(8):
    _h-=(_m.pi*_h*(3*_a*_a+_h*_h)/6-30e-6/768)/(_m.pi*(_a*_a+_h*_h)/2)
check_rel('cap_height_mm',_h*1e3,0.35634432538241174)
check_rel('legacy_splash_K',_m.sqrt(1200*36**2*0.0042/0.072)*(1200*36*0.0042/(0.8*(36/0.0042)**0.6))**0.25,300.47220342698535)
check_rel('legacy_impact_ohnesorge',0.8*(36/0.0042)**0.6/_m.sqrt(1200*0.072*0.0042),304.1167892871739)
check_rel('yield_thickness_mm',_t/(1200*9.80665)*1e3,5.098581064889641)
_xi=_t/(1200*9.80665*0.008);_up=_n/(_n+1)*(1200*9.80665/_K)**(1/_n)*(0.008*(1-_xi))**((_n+1)/_n)
check_rel('hb_plug_cm_s',_up*100,4.29131858506024)
check_rel('hb_mean_cm_s',_up*(1-(1-_xi)*_n/(2*_n+1))*100,3.922706029160362)
check_rel('co2_cloud_30ml_ml',0.0006363388598392375*188.9*293.15/101325*1e6,347.77126054100876)
# 55 — portal on any surface and floor traversal
check_rel('floor_slide_ellipse',(.4/1.3)**2,0.09467455621301776)
check_rel('floor_deep_ellipse',(1.35/1.3)**2,1.0784023668639056)
check_rel('box_face_slide_ellipse',(.2/.6)**2,1/9)
check_rel('floor_fall_speed_m_s',_m.sqrt(2*9.80665*1.75/2),4.142660678839144)
check_rel('floor_climb_speed_m_s',_m.sqrt(2*9.80665*1.75),5.85860691632405)
# 56 — synthesized sound
_c=lambda T:331.3*_m.sqrt(1+T/273.15)
check_rel('sound_speed_20C',_c(20),343.21462268256795)
check_rel('sound_delay_34m_s',34.32146/_c(20),0.1,1e-6)
check_rel('sound_spread_4m_db',20*_m.log10(1/4),-12.041199826559248)
check_rel('sound_air_cutoff_25m_hz',16000/(1+25/25),8000)
check_rel('jet_whistle_hz',0.2*_v/_d,856.2033094365023)
check_rel('shot_kinetic_j',0.5*30e-6*1200*_v**2,27.075000000000003)
check_rel('co2_hiss_s',0.012+0.06+0.0006363388598392375/0.02,0.10381694299196187)
check_rel('step_rate_hz',1.4/(0.415*1.75),1.927710843373494)
# 57 — portal molded to the terrain
_A=_m.pi*1.4*2.8/4;_cb=0.7419094275196515;_ab=_m.sqrt(_A*_cb/(2*_m.pi))
check_rel('drape_area_m2',_A,3.078760800517997)
check_rel('drape_film_um',30e-6/_A*1e6,9.744180189299715)
check_rel('drape_crate_a_m',_ab,0.6029391507313397)
check_rel('drape_crate_depth_m',2*_ab*(1+_m.sqrt(1-_cb**2)/_cb),2.2956899513027773)
_cg=1.3/_m.hypot(1.3,3.2);_ag=_m.sqrt(_A*_cg/(2*_m.pi))
check_rel('drape_grazing_cos',_cg,0.37637704695593804)
check_rel('drape_grazing_length_m',2*2*_ag/_cg,4.564008726262424)
check_rel('drape_grazing_area_m2',_m.pi*_ag*2*_ag/_cg,_A)
# 58 — optics of the liquid mouth
def _K(k):
    a,b=1.0,_m.sqrt(1-k*k)
    for _ in range(40): a,b=(a+b)/2,_m.sqrt(a*b)
    return _m.pi/(2*a)
_al=lambda r:2*_K(1/r)-_m.pi
def _film(ci,h,l,n=1.333):
    ct=_m.sqrt(max(1-(1-ci*ci)/n**2,0));s=_m.sin(2*_m.pi*n*h*ct/l)**2
    f=lambda r:4*r*r*s/((1-r*r)**2+4*r*r*s)
    return .5*(f((ci-n*ct)/(ci+n*ct))+f((n*ci-ct)/(n*ci+ct)))
_h=30e-6/_A;_R1=(0.333/2.333)**2;_c=_m.sqrt(2*0.06/(1200*_h))
_w=_c*2*_m.pi/0.3;_mu=60/_w+6*_w**(0.45-1)
check_rel('film_one_face_R',_R1,0.020373187841971414)
check_rel('film_mean_R',2*_R1/(1+_R1),0.03993281690409661)
check_rel('film_normal_550nm',_film(1,_h,550e-9),0.03647180449049934)
check_rel('film_grazing_550nm',_film(0.1,_h,550e-9),0.8969587818242787)
check_rel('film_wave_speed_m_s',_c,3.2035193150231915)
check_rel('film_viscosity_30cm_pa_s',_mu,1.4878358304295483)
check_rel('film_damping_30cm_s',2*_mu/1200*(2*_m.pi/0.3)**2,1.0877297081559933)
check_rel('meniscus_capillary_mm',_m.sqrt(0.06/(1200*9.80665))*1e3,2.2580037787589378)
check_rel('ellis_alpha_1_5',_al(1.5),0.47774233738338356)
check_rel('ellis_alpha_2',_al(2),0.229908056035399)
check_rel('ellis_alpha_3',_al(3),0.09318081765967179)
check_rel('ellis_alpha_10',_al(10),0.007898469444918899)
check_rel('ellis_far_10',_m.pi/400,0.007853981633974483)
check_rel('ellis_shift_10m',_al(2)*(10+_m.sqrt(100+0.49))/2,2.301893492409502)

summary = {'markdown_files': len(mds), 'calculation_folders': len(folders), 'viewer_sections': len(sections),
           'equation_rows_including_cases': rows, 'local_links_checked': links,
           'arithmetic_examples': len(checks), 'errors': errors}
report = json.dumps({'summary': summary, 'arithmetic': checks}, ensure_ascii=False, indent=2) + '\n'
if args.output:
    args.output.write_text(report)
print(json.dumps(summary, ensure_ascii=False, indent=2))
sys.exit(1 if errors else 0)
