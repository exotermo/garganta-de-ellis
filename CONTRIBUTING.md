# Como contribuir

Este guia vale para o autor e para quem quiser propor mudanças. As regras técnicas do projeto estão em [AGENTS.md](AGENTS.md), e o estado atual está em [docs/CONTEXTO.md](docs/CONTEXTO.md). Leia os dois antes de mudar o código.

## Branches: Git Flow

```
main     ●──────────────●────────────────●        só versões lançadas (tag vX.Y.Z assinada)
          \            / \              /
release    \          ●   \            /           release/X.Y.Z: só ajustes finais e versão
            \        /     \          /
develop      ●──●──●───●────●──●──●──●            integração; base de todo trabalho novo
              \   /          \   /
feature        ●─●            ●─●                  feature/nome-curto
hotfix                                ●            hotfix/X.Y.Z sai de main, volta para main e develop
```

| Branch | Sai de | Volta para | Uso |
|---|---|---|---|
| `main` | — | — | Recebe só merges de `release/*` e `hotfix/*`. Cada merge ganha uma tag assinada |
| `develop` | `main` | — | Integração. É a branch padrão do repositório |
| `feature/<nome>` | `develop` | `develop` | Todo trabalho novo: recurso, correção não urgente, documentação |
| `release/<X.Y.Z>` | `develop` | `main` e `develop` | Sobe a versão no `Cargo.toml`/`Cargo.lock`, fecha o `CHANGELOG` e faz só correções de última hora |
| `hotfix/<X.Y.Z>` | `main` | `main` e `develop` | Correção urgente de uma versão publicada |

Os comandos usam só Git, sem a extensão `git-flow`:

```bash
# Começar um recurso
git switch develop && git pull
git switch -c feature/meu-recurso
# ... commits ...
git push -u origin feature/meu-recurso      # abrir Pull Request para develop

# Lançar a versão X.Y.Z
git switch develop && git pull
git switch -c release/X.Y.Z
#   - atualizar version em Cargo.toml e os 4 pacotes em Cargo.lock
#   - mover "Não lançado" do CHANGELOG para "## [X.Y.Z] — AAAA-MM-DD"
git commit -m "chore(release): X.Y.Z"
git switch main && git merge --no-ff release/X.Y.Z
git tag -s vX.Y.Z -m "garganta-de-ellis X.Y.Z"
git switch develop && git merge --no-ff release/X.Y.Z
git push origin main develop vX.Y.Z         # a tag dispara o workflow de release
git branch -d release/X.Y.Z
```

`main` e `develop` são protegidas: exigem Pull Request, CI verde e commits assinadas, e não aceitam force-push. O workflow de release confere se a tag é igual à versão do `Cargo.toml`.

## Commits assinadas

Todas as commits e tags são assinadas com uma chave SSH. Configure **só no seu clone**, trocando os valores entre `<>` pelos seus:

```bash
git config user.name  "<seu nome>"
git config user.email "<id>+<usuario>@users.noreply.github.com"   # e-mail privado do GitHub
git config gpg.format ssh
git config user.signingkey ~/.ssh/<sua_chave>.pub
git config commit.gpgsign true
git config tag.gpgsign true
# Verificação local das assinaturas
printf '%s %s\n' "$(git config user.email)" "$(cat ~/.ssh/<sua_chave>.pub)" > .git/allowed_signers
git config gpg.ssh.allowedSignersFile .git/allowed_signers
```

Use o e-mail `noreply` mostrado em *Settings → Emails* para não publicar seu endereço pessoal no histórico.

Para o GitHub mostrar **Verified**, duas condições precisam valer:

- a chave pública está cadastrada na conta como **Signing Key** (*Settings → SSH and GPG keys*), além de chave de autenticação;
- o e-mail da commit pertence à conta (o `noreply` sempre pertence).

Para conferir localmente: `git log --show-signature -1` e `git verify-tag vX.Y.Z`.

## Mensagens: Conventional Commits

```
<tipo>(<escopo opcional>): <resumo no imperativo, minúsculo>

<corpo: o porquê, o que foi testado de fato>
```

| Tipo | Quando |
|---|---|
| `feat` | Recurso novo |
| `fix` | Correção de defeito |
| `docs` | Documentação, MathML, README |
| `test` | Só testes |
| `refactor` | Mudança interna sem efeito de comportamento |
| `ci` | Workflows |
| `chore` | Versão, `.gitignore`, manutenção |

Escopos usuais: `core`, `render`, `cli`, `desktop`, `matematica`, `spacetime`, `handheld`.

## Checklist antes do Pull Request

1. `bash scripts/check.sh` passa (formatação, Clippy com avisos como erros, testes). Numa máquina já preparada, acrescente `--offline`.
2. Se mudou shader, GPU ou desktop: `bash scripts/cargo.sh test -p portal-desktop -- --ignored --test-threads=1`. Vulkan por software não equivale a GPU física; diga qual adaptador foi usado.
3. Cálculo novo: documente na pasta MathML da família (unidades, hipóteses, exemplo e código) e copie a MathML para `docs/matematica/index.xhtml`.
4. `python3 -I scripts/verify-docs.py` sem erros. Não rode os `verify-docs.py` de `docs/pesquisa/*`: eles gravam nas pastas históricas.
5. Atualize `docs/CONTEXTO.md` e o `CHANGELOG.md` (seção "Não lançado").
6. Não acrescente nem atualize dependências sem uma razão registrada.
7. Portal, campo fictício e distorção são hipóteses de projeto. Não os apresente como previsão.
8. Evidência nova vai para uma pasta nova em `docs/pesquisa/`. Não altere registros antigos.

O CI roda os passos 1, 2 (em lavapipe) e 4, além do build release, em toda branch do Git Flow e em todo Pull Request.
