# 🪙 Wallet-Live Premium

Uma aplicação de gerenciamento e monitoramento de carteira de ativos em tempo real, construída com foco em alta performance, robustez e uma interface moderna e responsiva. 

O projeto utiliza **Rust** no backend para garantir segurança de memória e velocidade extrema, combinado com **Askama Templates** e **TailwindCSS** para uma experiência visual fluida e moderna com efeitos de *glassmorphism*.

---

## 🚀 Funcionalidades Principais

- **📊 Dashboard Interativo:** Gráficos interativos de histórico de preços dos ativos integrados com ApexCharts.
- **🔐 Autenticação Segura:** Fluxo de login e registro de usuários separados com senhas criptografadas de forma segura e sessões via cookies HTTP-only.
- **💼 Portfólio de Ativos:** Visão em tempo real da quantidade de ativos, valor unitário atual e variação de ganho/perda de forma automatizada.
- **📈 Histórico de Transações Polido:** Painel retrátil detalhando o preço de compra histórico, quantidade adquirida e variação exata para cada transação individual com datas formatadas de forma legível (`DD/MM/YYYY HH:MM:SS`).
- **✏️ Gerenciamento Flexível (CRUD):** Criação de novos ativos e edição rápida de nomes e preços unitários diretamente pela dashboard.

---

## 🛠️ Tecnologias Utilizadas

- **Linguagem:** [Rust (Edition 2024)](https://www.rust-lang.org/)
- **Servidor Web:** [Axum v0.8](https://github.com/tokio-rs/axum)
- **Engine de Templates:** [Askama](https://github.com/djc/askama) (Templates HTML compilados em tempo de compilação para velocidade máxima)
- **Banco de Dados & ORM:** [PostgreSQL](https://www.postgresql.org/) & [SQLx](https://github.com/launchbadge/sqlx) (Consultas SQL seguras e assíncronas)
- **Estilização:** [TailwindCSS](https://tailwindcss.com/)
- **Gráficos:** [ApexCharts](https://apexcharts.com/)

---

## 📦 Como Rodar o Projeto Localmente

### Pré-requisitos
Certifique-se de ter instalado em sua máquina:
- [Rust & Cargo](https://rustup.rs/)
- [Docker](https://www.docker.com/) (para subir o banco de dados facilmente com Docker Compose)

---

### Passo 1: Clonar o Repositório
```bash
git clone https://github.com/nathocosta/wallet-live.git
cd wallet-live
```

### Passo 2: Inicializar o Banco de Dados
A aplicação possui suporte nativo a Docker Compose para inicializar o PostgreSQL com uma única linha de comando:

```bash
docker compose up -d
```

### Passo 3: Configurar as Variáveis de Ambiente
Crie um arquivo `.env` na raiz do projeto contendo a URL de conexão do banco de dados (o arquivo `.env` já está configurado no `.gitignore` para proteção):

```env
DATABASE_URL=postgres://postgres:postgres@localhost:5432/postgres
```

### Passo 4: Executar as Migrações do Banco
A aplicação roda as migrações automaticamente ao iniciar, mas se preferir rodar manualmente utilizando a CLI do SQLx:

```bash
cargo sqlx migrate run
```

### Passo 5: Iniciar o Servidor de Desenvolvimento
Agora, basta compilar e rodar a aplicação:

```bash
cargo run
```

O servidor estará disponível em: **`http://localhost:3000`**

---

## 🧪 Rodando os Testes

O projeto conta com suítes de testes unitários e de integração utilizando snapshots com a biblioteca `insta`. Para rodar os testes:

```bash
cargo test
```

---

## 📂 Estrutura do Projeto

```text
├── migrations/       # Migrações SQL do banco de dados
├── src/
│   ├── auth/         # Lógica de usuários e autenticação por tokens
│   ├── routes/       # Handlers HTTP, rotas front-end e APIs do sistema
│   ├── filters.rs    # Filtros personalizados askama (formatação de moedas, datas e decimais)
│   ├── models.rs     # Modelos estruturais e esquemas de dados
│   ├── repository.rs # Abstração das consultas SQL com SQLx
│   └── main.rs       # Ponto de entrada do sistema
├── templates/        # Arquivos de interface HTML (login, register, dashboard de assets)
└── Cargo.toml        # Dependências e configurações do Rust
```
