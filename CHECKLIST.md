# Checklist de estudo: CRUD de Customers no Laravel Rust

Projeto de estudo. O objetivo é aprender Rust e o Laravel Rust construindo um CRUD completo, usando todas as peças: banco relacional, banco não relacional, Redis, fila e front em React.

Este arquivo lista o que fazer e como saber que ficou pronto. Ele não traz o código: cada etapa aponta o guia oficial onde está a resposta.

O código do projeto é todo em inglês: nomes de arquivos, tipos, funções, tabelas, colunas, rotas, chaves de cache, mensagens de commit e textos da interface. Só este checklist fica em português.

## O que será construído

Um cadastro de clientes (`name`, `email`, `phone`) com listar, ver, criar, editar e excluir.

Cada tecnologia tem um papel que faz sentido no problema:

| Peça                     | Papel no projeto                                                                       |
| ------------------------ | -------------------------------------------------------------------------------------- |
| Postgres (relacional)    | Guarda os clientes. É a fonte da verdade.                                              |
| Redis                    | Cache da listagem e do detalhe, apagado quando um cliente muda.                        |
| Fila                     | A cada criação, edição ou exclusão, um job registra o histórico fora da requisição.    |
| MongoDB (não relacional) | Guarda o histórico: um documento por evento, com o retrato do cliente naquele momento. |
| React + Inertia          | Telas de listagem, formulário e detalhe.                                               |

Fluxo de uma escrita: handler → service → repository (Postgres) → apaga o cache (Redis) → enfileira o job → o worker grava o histórico (MongoDB).

## Arquitetura de pastas

Back-end, dentro de `ferrum/src/`:

```
models/customer.rs                            dados do cliente (struct com #[model])
repositories/customer_repository.rs           trait CustomerRepository + implementação Postgres
repositories/customer_history_repository.rs   trait CustomerHistoryRepository + implementação MongoDB
services/customer_service.rs                  regras: orquestra repository, cache e fila
jobs/record_customer_history.rs               job da fila
http/handlers/customers.rs                    index, show, create, store, edit, update, destroy
routes/web.rs                                 rotas
```

Front-end, dentro de `ferrum/resources/js/`:

```
pages/Customers/Index.tsx                 páginas do Inertia: finas, só montam a tela
pages/Customers/Create.tsx
pages/Customers/Edit.tsx
pages/Customers/Show.tsx
features/customers/components/            CustomerForm, CustomerTable (a lógica de tela mora aqui)
features/customers/types.ts               tipo Customer compartilhado
components/ui/                            botão, input, etc. sem regra de negócio
layouts/AppLayout.tsx                     casca comum das páginas
```

As páginas precisam ficar em `pages/`: o `resources/views/app.html` resolve o componente por `resources/js/pages/<nome>.tsx`.

Essa arquitetura em camadas está registrada no `ferrum/AGENTS.md`, que é o que orienta qualquer agente de IA trabalhando no projeto.

## Como rodar comandos

Tudo roda dentro do container. A partir de `~/Projetos/pessoal/laravel-rust/`:

- Subir: `docker compose up -d`
- Logs do servidor, fila e Vite: `docker compose logs -f app`
- Comando do app: `docker compose exec app laravel <comando>`
- Testes do back: `docker compose exec app cargo test`
- Testes do front: `docker compose exec app npx vp test`
- Testes de mutação: `docker compose exec app cargo mutants` (depois de instalar na Etapa 10)
- Checar tipos do front: `docker compose exec app npm run types:check`

Guias oficiais: `https://github.com/laravel/rust-framework/blob/0.x/docs/<guia>.md`. Os nomes dos guias aparecem em cada etapa. Leia o guia antes de escrever o código da etapa.

---

## Etapa 0: Rust básico

Sem isto, o resto trava no compilador. Material: "The Rust Book" (`https://doc.rust-lang.org/book/`), capítulos 3 a 10.

- [x] Sei a diferença entre `let` e `let mut`.
- [x] Sei o que é ownership e a diferença entre `T`, `&T` e `&mut T`.
- [x] Sei usar `Option<T>` e `Result<T, E>`, e o que o operador `?` faz.
- [x] Sei declarar `struct`, `impl` e `trait`, e implementar um trait para uma struct.
- [x] Sei como funcionam módulos: `mod`, `pub`, `use` e o arquivo `mod.rs`.
- [x] Sei o básico de `async fn` e `.await`.
- [x] Li `src/app.rs`, `src/routes/web.rs`, `src/http/handlers/welcome.rs` e `src/models/user.rs` e entendo cada linha.

Pronto quando: você consegue explicar em voz alta o que `welcome.rs` faz e por que `show` é `pub async fn`.

## Etapa 1: Infraestrutura

Guias: `redis.md`, `cache.md`, `configuration.md`.

- [x] Adicionar um serviço `redis` no `compose.yml`, com `mem_limit`.
- [x] Adicionar um serviço `mongo` no `compose.yml`, com `mem_limit` e volume nomeado.
- [x] Não publicar as portas desses dois serviços no host; o app os alcança pelo nome do serviço.
- [x] Ajustar `REDIS_URL` no `.env` para o host do serviço.
- [x] Criar a variável de ambiente com a URL do MongoDB no `.env`.
- [x] `docker compose up -d` sobe quatro containers sem erro.

Pronto quando: `docker compose exec redis redis-cli ping` responde `PONG` e `docker compose exec mongo mongosh --eval 'db.runCommand({ ping: 1 })'` responde `ok: 1`.

## Etapa 2: Model e migration (Postgres)

Guias: `migrations.md`, `schema.md`, `models.md`, `factories.md`.

- [x] Criar a migration da tabela `customers` com `laravel make:migration`.
- [x] Colunas: `id`, `name`, `email` (único), `phone` (opcional), timestamps.
- [x] Rodar `laravel migrate` e conferir com `laravel migrate:status`.
- [x] Criar `src/models/customer.rs` com a struct `Customer` e registrar o módulo em `src/models/mod.rs`.
- [x] Criar a factory do `Customer` no mesmo arquivo do model.

Pronto quando: a tabela existe (`docker compose exec db psql -U postgres laravel -c '\d customers'`) e o projeto compila.

## Etapa 3: Interface e repository

Guias: `queries.md`, `container.md`.

- [x] Criar o módulo `src/repositories/` e registrar em `src/lib.rs`.
- [x] Declarar o trait `CustomerRepository` com as operações: listar, buscar por id, criar, atualizar, excluir.
- [x] Decidir o tipo de retorno de cada operação. Buscar por id pode não achar: qual tipo expressa isso?
- [x] Criar a struct que implementa o trait usando o Postgres.
- [x] Registrar a implementação no container para que possa ser injetada.
- [x] Descobrir no guia `container.md` como injetar por trait, e não pela struct concreta.

Pronto quando: o projeto compila e trocar a implementação exigiria mexer em um único lugar.

Pergunta para pensar: métodos `async` em trait têm uma particularidade em Rust. Qual é, e como o guia resolve?

## Etapa 4: Service

Guias: `container.md`, `errors.md`.

- [ ] Criar `src/services/customer_service.rs` e registrar o módulo.
- [ ] O service recebe o repository por injeção; ele não conhece o Postgres.
- [ ] Um método por caso de uso: listar, buscar, criar, atualizar, excluir.
- [ ] Regra de negócio fica aqui. Exemplo: e-mail duplicado deve virar um erro claro.
- [ ] Registrar o service no container.

Pronto quando: o service compila sem importar nada de `laravel::db`.

## Etapa 5: Handlers, validação e rotas

Guias: `handlers.md`, `routing.md`, `validation.md`, `requests.md`, `responses.md`, `inertia.md`.

- [ ] Criar `src/http/handlers/customers.rs` com `index`, `show`, `create`, `store`, `edit`, `update`, `destroy`.
- [ ] Cada handler recebe o service por injeção e só faz três coisas: ler a entrada, chamar o service, responder.
- [ ] Criar a struct de entrada do formulário e validar com `Valid<T>`.
- [ ] Regras: `name` obrigatório, `email` obrigatório e com formato válido, `phone` opcional.
- [ ] `index`, `show`, `create` e `edit` respondem com página do Inertia; `store`, `update` e `destroy` redirecionam.
- [ ] Registrar as rotas em `src/routes/web.rs`.

Pronto quando: `laravel route:list` mostra as sete rotas de customers.

## Etapa 6: Front em React

Guia: `inertia.md`. Documentação do Inertia: `https://inertiajs.com`.

- [ ] Criar `features/customers/types.ts` com o tipo `Customer`.
- [ ] Criar `layouts/AppLayout.tsx` e usar nas quatro páginas.
- [ ] Criar `CustomerTable` e a página `Customers/Index`.
- [ ] Criar `CustomerForm`, reutilizado por `Customers/Create` e `Customers/Edit`.
- [ ] O formulário usa o helper de formulário do Inertia e mostra os erros de validação vindos do servidor.
- [ ] Criar `Customers/Show`.
- [ ] Excluir pede confirmação antes de enviar.
- [ ] Navegação entre telas usa o `Link` do Inertia, sem recarregar a página.
- [ ] `npm run types:check` e `npm run check` passam.

Pronto quando: pelo navegador você cria, edita, vê e exclui um cliente, e um e-mail inválido mostra o erro no campo.

## Etapa 7: Cache com Redis

Guias: `cache.md`, `redis.md`.

- [ ] Trocar `CACHE_STORE` para `redis` no `.env`.
- [ ] No service, guardar em cache a listagem e o detalhe, com tempo de expiração.
- [ ] Definir o padrão das chaves. Exemplo de formato: `customers:list` e `customers:<id>`.
- [ ] Apagar as chaves certas em criar, atualizar e excluir.
- [ ] Decidir de propósito onde mora o cache: no service ou num repository decorador que embrulha o do Postgres. Anote o motivo da escolha.

Pronto quando: depois de abrir a listagem, `docker compose exec redis redis-cli KEYS '*'` mostra a chave; depois de editar um cliente, a chave some e a listagem traz o dado novo.

## Etapa 8: Histórico no MongoDB

O framework não tem driver de MongoDB. Use a crate oficial `mongodb` (`https://docs.rs/mongodb`).

- [ ] Adicionar a crate `mongodb` no `Cargo.toml`.
- [ ] Criar uma seção de configuração que lê a URL do MongoDB do `.env`.
- [ ] Registrar o cliente do MongoDB como singleton no container.
- [ ] Declarar o trait `CustomerHistoryRepository`: registrar um evento e listar os eventos de um cliente.
- [ ] Criar a implementação com MongoDB, gravando na coleção `customer_history`.
- [ ] Formato do documento: id do cliente, tipo do evento (`created`, `updated`, `deleted`), data e o retrato dos dados.
- [ ] Mostrar o histórico na página `Customers/Show`.

Pronto quando: `docker compose exec mongo mongosh --eval 'db.getSiblingDB("<seu banco>").customer_history.find()'` lista os documentos.

Pergunta para pensar: por que o histórico cabe melhor num banco de documentos do que numa tabela relacional?

## Etapa 9: Fila

Guia: `queues.md`.

- [ ] Criar `src/jobs/record_customer_history.rs` com o job `RecordCustomerHistory` e registrar o módulo.
- [ ] O job carrega só o necessário para trabalhar depois. O que acontece se o cliente for excluído antes do job rodar?
- [ ] O `handle` do job recebe o `CustomerHistoryRepository` por injeção e grava o evento.
- [ ] Configurar `tries` e `backoff`.
- [ ] O service enfileira o job em criar, atualizar e excluir, no lugar de gravar o histórico direto.
- [ ] Forçar uma falha (parar o container do `mongo`) e observar as tentativas no log.
- [ ] Ver o job em `laravel queue:failed` e reenviar com `laravel queue:retry` depois de religar o `mongo`.
- [ ] Opcional: trocar `QUEUE_CONNECTION` para `redis` e ver a fila sair do Postgres.

Pronto quando: criar um cliente responde na hora, o log mostra o worker processando o job e o documento aparece no MongoDB logo depois.

## Etapa 10: Testes

Guias: `testing.md`, `database.md` (seção SQLite), `factories.md`.

A regra desta etapa é usar o mínimo de mock. Os testes de feature passam pelo caminho real: rota → handler → service → repository → banco. O banco dos testes é SQLite, que roda dentro do próprio processo e dispensa servidor.

O que é real e o que é falso nos testes:

| Peça             | Nos testes                                                                        |
| ---------------- | --------------------------------------------------------------------------------- |
| Banco relacional | Real, em SQLite. Repository e service verdadeiros.                                |
| Cache            | Real, no store `memory` (já vem assim em `src/testing.rs`).                       |
| Fila             | Real, na conexão `sync`: o job roda na hora, dentro do teste.                     |
| MongoDB          | O único falso: um `CustomerHistoryRepository` em memória, trocado com `app.swap`. |

É no MongoDB que a interface se paga: sem o trait, não haveria como trocar a implementação.

### Preparar o SQLite

- [ ] Ligar a feature `database-sqlite` no `Cargo.toml`, ao lado da `database-postgres`.
- [ ] Apontar os testes para o SQLite em `src/testing.rs`, acrescentando `DATABASE_URL` e `DB_CONNECTION` na lista do `with_envs`. Esse arquivo é o equivalente ao `phpunit.xml` do Laravel PHP: toda a configuração de teste fica nele.
- [ ] Não criar `.env.testing`. O framework aceita esse arquivo, mas aqui a configuração de teste mora só no código.
- [ ] Manter o `refresh_database`, para cada teste começar com o banco limpo.
- [ ] Rodar os dois testes que já existem (`welcome.rs` e `api.rs`) e ver passar em SQLite.

Pronto quando: `cargo test` passa com o container `db` parado.

### Testes unitários

Função pura, sem framework, sem banco. Usam o `#[test]` comum do Rust, num módulo `#[cfg(test)]` no fim do próprio arquivo.

- [ ] Separar em funções puras a lógica que não depende de nada externo. Candidatos: montagem das chaves de cache, montagem do documento de histórico a partir de um `Customer`, normalização de `email` e `phone`.
- [ ] Um teste unitário para cada uma dessas funções, incluindo os casos de borda.
- [ ] Nenhum teste unitário recebe `app: Application`.

Pronto quando: os testes unitários rodam em milissegundos e não tocam em banco nem em rede.

### Testes de feature

Em `tests/customers.rs`, com `#[laravel::test]` e `app: Application`. Use a factory do `Customer` para preparar dados.

- [ ] Um teste para cada uma das sete rotas do CRUD.
- [ ] Depois de cada escrita, conferir o banco com as asserções de banco (`assert_database_has` e as outras do guia).
- [ ] Validação: `name` vazio, `email` inválido e `email` duplicado.
- [ ] Cache: listar, editar e listar de novo devolve o dado novo.
- [ ] Trocar o `CustomerHistoryRepository` pelo falso em memória e conferir que criar, editar e excluir registram os eventos `created`, `updated` e `deleted`.
- [ ] Testar o job `RecordCustomerHistory` diretamente, em arquivo próprio.
- [ ] `cargo test`, `cargo clippy --all-targets` e `cargo fmt` passam.

Pronto quando: `docker compose exec app cargo test` termina sem falhas, com `db`, `redis` e `mongo` parados.

### Testes de mutação

Ferramenta: `cargo-mutants` (`https://mutants.rs`). Ela altera o código de propósito (troca `==` por `!=`, substitui o corpo de uma função por um valor padrão), roda a suíte e lista os mutantes que sobreviveram. Mutante sobrevivente é código que nenhum teste confere de verdade.

- [ ] Instalar o `cargo-mutants` pelo `Dockerfile`, para não sumir a cada rebuild da imagem.
- [ ] Listar os mutantes sem rodar nada: `cargo mutants --list`. Ver quantos são e onde caem.
- [ ] Primeira rodada num alvo pequeno: `cargo mutants -f src/services/customer_service.rs`.
- [ ] Ler o resultado: quantos `caught`, `missed`, `unviable` e `timeout`. Saber o que cada um significa.
- [ ] Para cada `missed`, decidir: falta um teste, ou o código é dispensável? Escrever o teste ou apagar o código.
- [ ] Rodar em paralelo com `-j 2` e comparar o tempo. O container tem teto de 6 GB; subir o `-j` com cuidado.
- [ ] Rodar no projeto inteiro e anotar o tempo total.
- [ ] Deixar de fora da mutação o que não faz sentido mutar (código gerado, `main.rs`), pela configuração em `.cargo/mutants.toml`.

Pronto quando: a rodada completa termina sem nenhum `missed` em `src/services/` e `src/repositories/`.

Pergunta para pensar: 100% de cobertura de linha e mutante sobrevivente podem acontecer juntos. Como?

Pergunta para pensar: os testes rodam em SQLite e a aplicação roda em Postgres. O que pode passar no teste e quebrar em produção? Descubra se a regra de e-mail duplicado se comporta igual nos dois bancos.

## Etapa 11: Testes do front (Vitest)

O Vitest já vem embutido no Vite Plus: o comando é `vp test`. Documentação: `https://vitest.dev` e `https://testing-library.com/docs/react-testing-library/intro`.

A regra do mínimo de mock vale aqui também. Ela só funciona se os componentes de `features/customers/components/` receberem tudo por props e não chamarem o Inertia direto. Quem fala com o Inertia são as páginas em `pages/`. Componente que só recebe props é testado sem mock nenhum.

### Preparar

- [ ] Rodar `npx vp test` uma vez e ver a mensagem de "nenhum teste encontrado".
- [ ] Instalar como dependência de desenvolvimento: `@testing-library/react`, `@testing-library/user-event` e `jsdom`.
- [ ] Configurar o ambiente `jsdom` para os testes. Descobrir na documentação do Vite Plus onde fica a configuração de teste.
- [ ] Criar o script `test` no `package.json`.
- [ ] Os arquivos de teste ficam ao lado do que testam: `CustomerForm.test.tsx` junto de `CustomerForm.tsx`.

### Testes unitários do front

- [ ] Separar em funções puras a lógica de tela. Candidatos: formatar `phone`, formatar a data de um evento do histórico, traduzir o tipo do evento (`created`, `updated`, `deleted`) no texto mostrado.
- [ ] Um teste para cada função, com os casos de borda.

### Testes de componente

- [ ] `CustomerTable`: mostra uma linha por cliente e um estado vazio quando a lista vem vazia.
- [ ] `CustomerForm`: mostra os valores iniciais ao editar.
- [ ] `CustomerForm`: mostra no campo certo o erro de validação recebido por props.
- [ ] `CustomerForm`: ao enviar, chama a função recebida por props com os dados digitados.
- [ ] Os testes procuram os elementos como o usuário procura (pelo rótulo, pelo texto, pelo papel), não por classe CSS.
- [ ] `npx vp test`, `npm run types:check` e `npm run check` passam.

Pronto quando: `docker compose exec app npx vp test` termina sem falhas e nenhum teste de componente precisou de mock do Inertia.

## Etapa 12: Testes E2E (Playwright)

Documentação: `https://playwright.dev`.

E2E é a camada sem mock nenhum: um navegador de verdade usa o sistema inteiro, com Postgres, Redis, fila e MongoDB ligados.

### Preparar

- [ ] Adicionar um serviço `e2e` no `compose.yml` com a imagem oficial do Playwright e `mem_limit`.
- [ ] Fazer esse serviço não subir junto com o `docker compose up -d` normal. Dica: `profiles`.
- [ ] Instalar `@playwright/test` como dependência de desenvolvimento, na mesma versão da imagem. Versões diferentes fazem o Playwright não achar o navegador.
- [ ] Criar `ferrum/playwright.config.ts` com a `baseURL` do app e a pasta `ferrum/e2e/` para os testes.
- [ ] Resolver o problema do Vite: o navegador roda em outro container, e lá `localhost:5173` não é o Vite. Há dois caminhos: testar contra o build de produção (`npm run build`), ou fazer o serviço `e2e` compartilhar a rede do `app`. Escolha um e anote o motivo.
- [ ] Decidir qual banco o E2E usa. Rodar contra o banco de desenvolvimento suja os seus dados; como isolar?

### Fluxos

- [ ] Criar um cliente e vê-lo na listagem.
- [ ] Enviar o formulário com e-mail inválido e ver o erro no campo.
- [ ] Editar um cliente e ver o dado novo na listagem.
- [ ] Excluir um cliente: confirmar, e ele some da listagem.
- [ ] Abrir o detalhe de um cliente e ver o histórico com o evento `created`. Esse teste só passa se o worker da fila e o MongoDB estiverem funcionando.
- [ ] Cada teste prepara os próprios dados e não depende da ordem de execução.
- [ ] Provocar uma falha de propósito e abrir o relatório HTML e o trace do Playwright.

Pronto quando: a suíte E2E passa duas vezes seguidas, sem limpar nada à mão entre as duas.

Pergunta para pensar: o teste de feature em Rust e o E2E cobrem o mesmo fluxo de criar cliente. O que cada um pega que o outro não pega? Quantos E2E vale a pena ter?

## Etapa 13: Conferência final

Faça uma vez, do começo ao fim, pelo navegador:

- [ ] Criar um cliente: aparece na listagem.
- [ ] Linha no Postgres: `select * from customers`.
- [ ] Chave no Redis depois de abrir a listagem.
- [ ] Documento `created` no MongoDB.
- [ ] Editar o cliente: a chave do Redis some, a listagem mostra o dado novo, surge um documento `updated`.
- [ ] Excluir o cliente: some da listagem e do Postgres, o histórico continua no MongoDB.
- [ ] Parar o `redis` e descobrir o que o app faz. Era o que você esperava?

## Para ir além

- [ ] Paginação e busca por nome na listagem (`pagination.md`).
- [ ] Login protegendo as rotas (`authentication.md`).
- [ ] Ligar SSR e comparar o HTML inicial (`INERTIA_SSR=true`, `npm run build:ssr`).
- [ ] Rodar em modo produção: `npm run build` e `cargo run --release`.

## Pensamento futuro: pacotes do ecossistema Laravel em Rust

Para depois do checklist. Não faz parte do CRUD.

O Laravel Rust acabou de sair e ainda não tem ecossistema de pacotes. A ideia é trazer para Rust os pacotes mais usados do Laravel PHP: os oficiais, os da Spatie e os da comunidade.

O framework já prevê pacotes: são crates Rust comuns que dependem de `laravel-rust` e se ligam ao app por um service provider, podendo trazer configuração, services, rotas, middleware, views, assets, migrations e comandos. Guia: `packages.md`.

Antes de começar qualquer um, conferir de novo se ele já existe: o framework muda rápido e outra pessoa pode ter publicado.

### O que já vem no framework

Estes pacotes do Laravel PHP não precisam ser portados, porque a função já é nativa:

| Pacote no PHP | No Laravel Rust                          | Guia               |
| ------------- | ---------------------------------------- | ------------------ |
| Scout         | busca em models                          | `search.md`        |
| Pennant       | feature flags                            | `feature-flags.md` |
| Socialite     | login social (Google, GitHub, Microsoft) | `social-login.md`  |
| Reverb        | servidor WebSocket                       | `websockets.md`    |
| SDK do Sentry | traces por OpenTelemetry                 | `tracing.md`       |

### Candidatos: pacotes oficiais do Laravel

- [ ] Horizon: painel para acompanhar filas, jobs falhos e tempo de espera. Tamanho: grande.
- [ ] Telescope: painel de depuração com requisições, queries, jobs e exceções. Tamanho: grande.
- [ ] Pulse: painel de métricas de uso e gargalos. Tamanho: grande.
- [ ] Cashier: assinaturas e cobrança com Stripe. Tamanho: grande.
- [ ] Passport: servidor OAuth2. Tamanho: grande.
- [ ] Sanctum: tokens de API. Conferir antes no `authentication.md` quanto disso já é nativo. Tamanho: médio.
- [ ] Fortify: autenticação em dois fatores e fluxos de conta prontos. Tamanho: médio.

### Candidatos: pacotes da Spatie

- [ ] `laravel-activitylog`: registro de atividade. O `customer_history` deste checklist já é o rascunho. Tamanho: pequeno.
- [ ] `laravel-permission`: papéis e permissões em banco. O framework tem policies (`#[policy]`), mas não papéis. Tamanho: médio.
- [ ] `laravel-query-builder`: filtros, ordenação e includes a partir da URL. Tamanho: médio.
- [ ] `laravel-medialibrary`: arquivos ligados a models, com conversões de imagem. Tamanho: médio.
- [ ] `laravel-backup`: backup do banco e dos arquivos para um disco. Tamanho: médio.
- [ ] `laravel-settings`: configurações guardadas em banco, com tipo. Tamanho: pequeno.
- [ ] `laravel-sluggable`: slug gerado a partir de um campo do model. Tamanho: pequeno.
- [ ] `laravel-tags`: tags em qualquer model. Tamanho: pequeno.
- [ ] `laravel-translatable`: campos traduzíveis no model. Tamanho: pequeno.

### Candidatos: pacotes da comunidade

- [ ] Filament: painel administrativo gerado a partir dos models. É o maior de todos; no Rust teria que nascer sobre Inertia + React. Tamanho: enorme.
- [ ] Laravel Excel: importar e exportar planilhas, com fila. Tamanho: médio.
- [ ] DomPDF: gerar PDF a partir de uma view. Tamanho: médio.
- [ ] Tenancy (`stancl/tenancy`): multi-tenant por banco ou por coluna. Tamanho: grande.
- [ ] Debugbar: barra de depuração na página, em desenvolvimento. Tamanho: médio.
- [ ] Scribe ou L5-Swagger: documentação de API e OpenAPI geradas a partir das rotas. Tamanho: médio.
- [ ] Intervention Image: redimensionar e converter imagens, integrado aos discos do framework. Tamanho: pequeno, por cima da crate `image`.

### O que não vale portar

Pacotes que existem para compensar algo do PHP e perdem o sentido em Rust:

- IDE Helper e Larastan: o compilador do Rust já sabe os tipos.
- `laravel-data` (objetos tipados de entrada e saída): `serde` e `Valid<T>` já fazem isso.
- Octane: o servidor Rust já é um processo persistente.
- Pint: `cargo fmt` já vem com a linguagem.
- Livewire: depende de PHP renderizando no servidor a cada interação.

### Como escolher

- Começar pelos pequenos. Um pacote pequeno publicado ensina o ciclo inteiro: service provider, migration, testes, publicação no crates.io e versionamento.
- Preferir o que você mesmo vai usar num projeto. Pacote sem uso real não amadurece.
- Painéis (Horizon, Telescope, Pulse, Filament) dão mais visibilidade, mas são meses de trabalho e têm front próprio.

O que pesar antes de começar:

- A favor: chegar cedo. O primeiro pacote de um tipo num ecossistema novo tende a virar a referência, e conta como open source visível.
- Contra: a API está em 0.1.x, com quebras previstas até a 1.0. Pacote feito agora pede manutenção a cada versão do framework.
- Contra: exige Rust mais avançado que o do CRUD (macros, traits genéricos, lifetimes), porque o pacote precisa funcionar com os models de qualquer app.
- Contra: a equipe do Laravel pode lançar a versão oficial de Horizon, Cashier ou Sanctum para Rust e tornar o seu pacote redundante. O risco é menor nos pacotes da Spatie e da comunidade.

Primeiros passos, quando chegar a hora:

- [ ] Ler o `packages.md` inteiro e montar o `example-package` que o guia ensina.
- [ ] Extrair o histórico de clientes deste projeto para uma crate separada, usada pelo `ferrum` como dependência local.
- [ ] Publicar essa crate como o primeiro pacote: um activity log para Laravel Rust.
