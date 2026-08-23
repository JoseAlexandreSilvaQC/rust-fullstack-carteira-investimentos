# Carteira de Investimentos Fullstack com Rust

Aplicação Fullstack desenvolvida em Rust para gerenciamento de uma carteira de investimentos.

O projeto utiliza uma API, banco de dados PostgreSQL, autenticação de usuários e uma interface web renderizada com Askama.

## Funcionalidades

- Cadastro e autenticação de usuários
- Autenticação utilizando cookies e JWT
- Cadastro de ativos de investimento
- Listagem de ativos
- Atualização de ativos
- Dashboard da carteira
- Exibição do valor total dos ativos cadastrados
- Persistência dos dados em PostgreSQL

## Tecnologias utilizadas

- Rust
- Axum
- SQLx
- PostgreSQL
- Askama
- Tokio
- JWT
- Docker
- HTML

## Melhoria implementada

Como evolução do projeto base, foi desenvolvido um dashboard para a carteira de investimentos.

Após realizar a autenticação, o usuário é direcionado para uma página que apresenta:

- Nome do usuário autenticado
- Ativos cadastrados
- Valor individual de cada ativo
- Valor total da carteira
- Mensagem informando quando não existem ativos cadastrados

O valor total é calculado a partir dos valores dos ativos recuperados do banco de dados.

## Como executar

É necessário ter Rust, Docker e PostgreSQL configurados no ambiente.

Configure a variável DATABASE_URL no arquivo .env de acordo com o banco de dados utilizado.

Para compilar o projeto:

    cargo build

Para executar os testes:

    cargo test

Para iniciar a aplicação:

    cargo run

A aplicação estará disponível em:

    http://localhost:3000

## Testes

Os testes automatizados das operações de ativos foram executados com sucesso.

Resultado:

    3 passed; 0 failed

Foram testadas as operações de:

- Criação de ativo
- Listagem de ativos
- Atualização de ativo

## O que aprendi

Durante o desenvolvimento deste desafio, pratiquei a construção de uma aplicação Fullstack utilizando Rust, incluindo:

- Criação de rotas com Axum
- Organização de uma aplicação web em Rust
- Persistência de dados com SQLx e PostgreSQL
- Autenticação de usuários
- Utilização de cookies e JWT
- Renderização de páginas HTML com Askama
- Criação de testes automatizados
- Integração entre backend, banco de dados e interface web

## Projeto

Este projeto foi desenvolvido como parte do desafio de Fullstack com Rust da Digital Innovation One.

Repositório:

https://github.com/JoseAlexandreSilvaQC/rust-fullstack-carteira-investimentos