# Ferrum

[English](README.md) | Português

Ferrum é um monolito full-stack escrito em Rust com [Laravel for Rust](https://laravel.com/rust/docs) e React. Uso o projeto para aprender Rust construindo uma aplicação só e mantendo ela viva enquanto estudo, então ele vai mudar bastante.

O nome é "ferro" em latim, de onde vem a ferrugem (rust).

## Situação

Começo. Hoje o projeto é o app inicial do Laravel for Rust rodando em Docker, conectado ao PostgreSQL, com as migrations aplicadas. O primeiro módulo, um cadastro de clientes, está sendo construído em cima disso.

O Laravel for Rust está em beta (0.1.x) e a API ainda pode quebrar entre versões. É um projeto de estudo e eu ainda não colocaria em produção.

## Stack

| Camada | Tecnologia | Estado |
| --- | --- | --- |
| Back-end | Rust 1.99, Laravel for Rust 0.1 | rodando |
| Front-end | React 19, TypeScript, Inertia 3, Tailwind CSS 4, Vite+ | rodando |
| Banco relacional | PostgreSQL 16 | rodando |
| Fila | Worker do Laravel for Rust no driver `database` | rodando |
| Cache | Redis | planejado |
| Banco de documentos | MongoDB | planejado |

## Arquitetura

O back-end é em camadas. O handler chama um service, o service depende de um trait de repository, e uma implementação desse trait fala com o banco. Handler nunca toca no banco, e o service nunca sabe qual banco está atrás do trait.

O Laravel for Rust recomenda um estilo mais direto. Escolhi as camadas porque quero praticar interface, repository e service em Rust.

A estrutura pretendida para o back-end:

```
ferrum/src/
  http/handlers/    entra a requisição, sai a resposta
  services/         regras de negócio
  repositories/     traits e suas implementações
  models/           models do banco
  jobs/             jobs da fila
  routes/           definição das rotas
```

No front-end, as páginas em `resources/js/pages/` são finas e são os únicos arquivos que falam com o Inertia. Os componentes em `resources/js/features/<domínio>/` recebem tudo por props, o que permite testá-los sem mock do Inertia.

## Testes

O plano é usar o mínimo possível de mock:

- Testes unitários em Rust com `#[test]`, para funções puras.
- Testes de feature com `#[laravel::test]`, que passam pelo handler, service e repository de verdade, em SQLite.
- Testes de mutação com `cargo-mutants`.
- Testes unitários e de componente no front-end com Vitest e Testing Library.
- Testes de ponta a ponta com Playwright, usando a stack inteira.

Hoje só existem os dois testes de feature que vêm no app inicial.

## Como rodar

É preciso ter Docker com Compose. Rust e Node rodam dentro do container, então nada mais é instalado na máquina.

A partir da raiz do repositório:

```sh
cp .env.example .env                 # depois defina MONGO_PASSWORD
cp ferrum/.env.example ferrum/.env
docker compose build
docker compose run --rm app npm install
docker compose run --rm app laravel key:generate
docker compose run --rm app laravel migrate
docker compose up -d
```

Depois abra http://localhost:8000. A primeira execução compila todas as dependências do Rust, o que leva um ou dois minutos.

A imagem cria um usuário com UID e GID 1000, para que os arquivos escritos no bind mount continuem editáveis na máquina. Se os seus forem diferentes, informe no build:

```sh
docker compose build --build-arg UID=$(id -u) --build-arg GID=$(id -g)
```

## Comandos úteis

```sh
docker compose logs -f app                     # servidor, worker da fila e Vite
docker compose exec app laravel route:list     # qualquer comando da aplicação
docker compose exec app cargo test             # testes do back-end
docker compose exec app npm run types:check    # checagem de tipos do front-end
```

## Estrutura do repositório

```
Dockerfile     Rust 1.99, Node 24 e a CLI do Laravel
compose.yml    a aplicação, PostgreSQL, Redis e MongoDB
ferrum/        a aplicação
```

## Licença

Este repositório não tem licença de código aberto. Ele é público para que o código possa ser lido.

A aplicação partiu do app inicial do Laravel for Rust, que o Laravel publica sob a licença MIT. Esse aviso continua em `ferrum/LICENSE.md` e cobre apenas o código do app inicial.
