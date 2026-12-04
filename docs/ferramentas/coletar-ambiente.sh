#!/usr/bin/env bash
# Inventário de leitura. Escreve somente em stdout; não instala nem altera drivers.
set -u
if [[ $# -gt 1 || (${1:-} != '' && ${1:-} != '--graphics') ]]; then
  printf 'Uso: bash %s [--graphics]\n' "$0" >&2
  exit 2
fi
run() {
  printf '\n$'
  printf ' %q' "$@"
  printf '\n'
  if ! command -v "$1" >/dev/null 2>&1; then
    printf 'INDISPONÍVEL NO PATH: %s\n' "$1"
    return 0
  fi
  "$@" 2>&1
  local result=$?
  printf '[exit=%d]\n' "$result"
  return 0
}
printf 'portal-sim: inventário de ambiente; origem deve ser identificada pelo operador\n'
run date -u '+%Y-%m-%dT%H:%M:%SZ'
run uname -srmo
run cat /etc/os-release
run getconf LONG_BIT
run getconf GNU_LIBC_VERSION
printf '\nCPU (campos selecionados de /proc/cpuinfo):\n'
awk -F: '/^(model name|vendor_id|cpu family|model|stepping|siblings|cpu cores)[[:space:]]*:/ {print} /^$/ {exit}' /proc/cpuinfo
printf '\nMemória (kB):\n'
awk '/^(MemTotal|MemAvailable|SwapTotal):/ {print}' /proc/meminfo
run df -h .
printf '\nDispositivos DRM visíveis:\n'
if [[ -d /dev/dri ]]; then run ls -l /dev/dri; else printf '/dev/dri não visível\n'; fi
printf '\nGPU/driver PCI (não comprova contexto gráfico utilizável):\n'
if command -v lspci >/dev/null 2>&1; then
  lspci -nnk | awk '/VGA compatible|3D controller|Display controller/ {remaining=4} remaining>0 {print; remaining--}'
else
  printf 'lspci indisponível\n'
fi
printf '\nPresença de variáveis da sessão (sem conteúdo):\n'
for name in DISPLAY WAYLAND_DISPLAY XDG_RUNTIME_DIR; do
  if [[ -v $name ]]; then printf '%s=definida\n' "$name"; else printf '%s=ausente\n' "$name"; fi
done
for tool in rustc cargo rustup cc pkg-config glxinfo eglinfo vulkaninfo; do
  printf '%s: ' "$tool"
  if ! command -v "$tool"; then printf 'indisponível no PATH\n'; fi
done
run rustc -Vv
run cargo -V
run cc --version
run pkg-config --version
if command -v rpm >/dev/null 2>&1; then
  run rpm -q mesa-dri-drivers mesa-vulkan-drivers vulkan-tools glx-utils
elif command -v dpkg-query >/dev/null 2>&1; then
  run dpkg-query -W libgl1-mesa-dri mesa-vulkan-drivers vulkan-tools mesa-utils
fi
printf '\nManifestos Vulkan (presença não comprova aceleração):\n'
for root in /usr/share/vulkan/icd.d /etc/vulkan/icd.d; do
  if [[ -d $root ]]; then run ls "$root"; fi
done
if [[ ${1:-} == '--graphics' ]]; then
  printf '\nConsultas gráficas opcionais; executar na sessão local do alvo:\n'
  if command -v timeout >/dev/null 2>&1; then
    for tool in glxinfo vulkaninfo; do
      if command -v "$tool" >/dev/null 2>&1; then
        if [[ $tool == glxinfo ]]; then run timeout 20s glxinfo -B; else run timeout 20s vulkaninfo --summary; fi
      fi
    done
    printf 'EGL/GLES: usar eglinfo e confirmar a versão do contexto no experimento Rust.\n'
  else
    printf 'timeout indisponível; consultas gráficas não executadas.\n'
  fi
else
  printf '\nConsultas glxinfo/vulkaninfo não executadas; usar --graphics na sessão local.\n'
fi
