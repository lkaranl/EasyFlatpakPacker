# EasyFlatpakPacker

Uma aplicação GUI nativa para Linux que facilita o empacotamento de qualquer binário em um Flatpak, abstraindo completamente a complexidade do terminal.

## Características

- Interface gráfica moderna com GTK4 e Libadwaita
- Sugestão automática de Application ID baseado no nome
- Validação de entradas em tempo real
- Log em tempo real do processo de build
- Build assíncrono que não trava a interface
- Manifesto Flatpak genérico com permissões comuns pré-configuradas

## Requisitos

### Dependências do Sistema

No PopOS/Ubuntu, instale as seguintes dependências:

```bash
sudo apt update
sudo apt install -y \
    libgtk-4-dev \
    libadwaita-1-dev \
    build-essential \
    pkg-config \
    flatpak \
    flatpak-builder
```

**Nota**: O projeto foi configurado para ser compatível com GTK4 4.6+ e Libadwaita 1.2+, que são as versões disponíveis nos repositórios padrão do PopOS/Ubuntu.

### Rust

O projeto requer Rust 2021 edition ou superior. Se você ainda não tem o Rust instalado:

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

## Compilação

```bash
cargo build --release
```

Para verificar o código sem compilar:

```bash
cargo check
```

## Executação

Após compilar, execute:

```bash
cargo run --release
```

Ou execute o binário diretamente:

```bash
./target/release/easy-flatpak-packer
```

## Como Usar

1. **Informações da Aplicação**:
   - Digite o nome da sua aplicação (ex: "Meu Utilitário")
   - O Application ID será sugerido automaticamente (ex: "com.example.MeuUtilitario")
   - Você pode editar o Application ID se desejar

2. **Selecionar Binário**:
   - Clique no botão de seleção de arquivo
   - Escolha o executável que deseja empacotar

3. **Gerar Flatpak**:
   - Clique em "Generate Flatpak"
   - Acompanhe o progresso no log
   - Aguarde a conclusão do build

4. **Instalar o Flatpak**:
   - Após o build bem-sucedido, siga as instruções no log para instalar e executar seu Flatpak

## Estrutura do Projeto

```
easy-flatpak-packer/
├── src/
│   ├── main.rs                      # Ponto de entrada da aplicação
│   ├── app/
│   │   ├── mod.rs                   # Módulo principal da lógica
│   │   ├── manifest.rs              # Geração de manifesto Flatpak
│   │   └── builder.rs               # Execução assíncrona do flatpak-builder
│   ├── ui/
│   │   ├── mod.rs                   # Módulo da interface
│   │   └── window.rs                # Janela principal e callbacks
│   └── templates/
│       └── manifest.yaml.tpl        # Template Askama do manifesto
├── resources/
│   ├── window.blp                   # Definição da UI em Blueprint
│   └── resources.gresource.xml      # Recursos GResource
├── Cargo.toml                       # Configuração do projeto e dependências
└── build.rs                         # Script de build
```

## Tecnologias Utilizadas

- **Linguagem**: Rust (Edition 2021)
- **GUI**: GTK4 e Libadwaita
- **Build System**: Cargo
- **Async Runtime**: Tokio
- **Template Engine**: Askama
- **Definição de UI**: Blueprint (.blp)

## Permissões Padrão do Flatpak

Os Flatpaks gerados incluem automaticamente as seguintes permissões:

- `--share=ipc`: Comunicação entre processos
- `--socket=wayland`: Suporte ao Wayland
- `--socket=x11`: Suporte ao X11 (fallback)
- `--device=dri`: Aceleração gráfica
- `--socket=pulseaudio`: Acesso ao áudio
- `--share=network`: Acesso à rede
- `--filesystem=home`: Acesso ao diretório home

## Licença

MIT OR Apache-2.0

## Contribuindo

Contribuições são bem-vindas! Sinta-se à vontade para abrir issues ou pull requests.
