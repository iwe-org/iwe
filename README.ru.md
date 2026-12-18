# IWE — граф знаний в Markdown для вас и ваших ИИ-агентов

IWE превращает папку с файлами Markdown в граф знаний, в котором вы и ваши ИИ-агенты можете вместе искать и обновлять информацию. Заметки остаются обычными файлами Markdown. Их можно хранить в Git и редактировать любыми инструментами.

Пишите в приложении iWe на Mac или в браузере. Через CLI или MCP-сервер агент может найти прошлые решения, перейти по ссылкам к связанным заметкам и обновить план проекта. IWE написан на Rust и работает локально без базы данных.

[![GitHub stars](https://img.shields.io/github/stars/iwe-org/iwe?style=flat)](https://github.com/iwe-org/iwe/stargazers)
[![Crates.io](https://img.shields.io/crates/v/iwe.svg)](https://crates.io/crates/iwe)
[![Downloads](https://img.shields.io/crates/d/iwe.svg)](https://crates.io/crates/iwe)
[![License](https://img.shields.io/crates/l/iwe.svg)](https://github.com/iwe-org/iwe/blob/master/LICENSE-APACHE)

[Быстрый старт](#быстрый-старт) · [Как это работает](#как-это-работает) · [ИИ-агенты](#ии-агенты) · [Приложения](#приложения-iwe-для-браузера-и-mac) · [Шаблоны](#шаблоны-рабочих-пространств) · [CLI](#cli) · [Сравнение](docs/comparison.md) · [iwe.md](https://iwe.md/?ref=readme-header)

[English](README.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md) · [한국어](README.ko.md) · [日本語](README.ja.md) · [Deutsch](README.de.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Français](README.fr.md) · **Русский**

**[Открыть iWe в браузере](https://app.iwe.md/?ref=readme-quickstart) · [Скачать для Mac](https://iwe.md/app/?ref=readme-download) · [Подключить ИИ-агента](#ии-агенты) · [Установить CLI](#быстрый-старт)**

<a href="https://iwe.md/app/?ref=readme-shot"><img src="https://iwe.md/images/app/GH-screen-1.1.png" alt="Планы проектов и связанные документы в iWe для Mac" width="820"></a>

Найдите все черновики проекта на любой глубине вложенности.

```console
$ iwe tree -k project
- [Project](project)
  - [Decisions](decisions)
    - [Storage](storage)
  - [Plan](plan)

$ iwe find --included-by project:0 --filter 'status: draft'
- [Storage](storage) <- [Decisions](decisions) · status: draft
```

`:0` позволяет переходить по ссылкам включения без ограничения глубины. Фильтр выбирает заметки с полем `status: draft` в блоке метаданных (frontmatter).

## Быстрый старт

**Используйте CLI** для работы с файлами Markdown в локальной папке.

```bash
brew install iwe-org/iwe/iwe
```

Установить IWE также можно через npm (`npm install -g @iwe-org/iwe`) или Cargo (`cargo install iwe iwes iwec`). Подробнее в [руководстве по установке](https://iwe.md/docs/getting-started/installation/).

Выполните эти команды в папке с заметками.

```bash
iwe init
iwe find --limit 10
iwe tree
```

`iwe init` создаёт файл `.iwe/config.toml`. Команда `iwe find --limit 10` выводит до десяти заметок. Команда `iwe tree` показывает их иерархию. Если ссылок включения нет, все заметки отображаются на одном уровне.

## Как это работает

Иерархию задают обычные ссылки Markdown. Так выглядит файл `project.md` из примера выше.

```markdown
# Project

[Plan](plan.md)

[Decisions](decisions.md)

See the [research notes](research.md) for background.
```

Если ссылка занимает отдельный абзац, это [ссылка включения](https://iwe.md/docs/concepts/inclusion-links/). В примере Plan и Decisions — дочерние заметки Project. Ссылка на Research внутри предложения считается перекрёстной, поэтому Research не входит в дерево проекта. У одной заметки может быть несколько родителей без дублирования файла.

[![Граф документации IWE](docs/docs-index.svg)](docs/feature-visualization.md)

*Граф документации IWE, экспортированный командой `iwe export` и визуализированный с помощью Graphviz. [Постройте свой граф](docs/feature-visualization.md).*

В нашем [тесте производительности](docs/benchmark.md) IWE построил граф из 20 000 заметок на ноутбуке меньше чем за секунду.

[Сравнение IWE с Marksman, Markdown Oxide, Obsidian и zk](docs/comparison.md).

## ИИ-агенты

Храните решения, спецификации и планы в Markdown, чтобы агент мог продолжить работу с того места, где остановился. Попробуйте такие запросы.

- Что мы решили насчёт хранения данных и почему?
- Обнови план проекта с учётом сегодняшних решений.
- Вынеси требования к аутентификации в отдельную заметку и проверь, что все ссылки по-прежнему работают.

При переименовании заметки через IWE все ссылки на неё обновляются. При редактировании через `iwe update` агент может проверить результат по [схеме документа](https://iwe.md/docs/concepts/document-schema/) и указать, сколько документов или блоков он собирается изменить. Если количество не совпадёт, IWE остановится до записи изменений.

С теми же заметками можно работать в Claude Code, Claude Desktop, Codex, Gemini, Cursor и любом инструменте с поддержкой [Model Context Protocol](https://modelcontextprotocol.io).

**Claude Code** — Установите плагин и выполните `/iwe:init` в каждом проекте, который агент должен запомнить.

```text
/plugin marketplace add iwe-org/skills
/plugin install iwe@iwe-org
/iwe:init
```

**Настройка MCP** — Замените `/absolute/path/to/notes` абсолютным путём к папке с заметками.

```json
{
  "mcpServers": {
    "iwe": {
      "command": "iwec",
      "args": ["--workspace", "/absolute/path/to/notes"]
    }
  }
}
```

Чтобы загружать сервер по мере необходимости через `npx`, укажите `"command": "npx"` и добавьте `"-y", "@iwe-org/mcp"` в начало массива `"args"`. Подробнее в [руководстве по подключению агентов](https://iwe.md/docs/agentic/).

<details>
<summary>Попросите агента с доступом к терминалу настроить IWE</summary>

```text
Настрой IWE для моих заметок. Установи его командой brew install iwe-org/iwe/iwe,
npm install -g @iwe-org/iwe или cargo install iwe iwes iwec. Выполни `iwe init`
в папке с моими заметками и добавь MCP-сервер `iwec`, указав в `--workspace`
путь к этой папке.
Документация: https://iwe.md/docs/agentic/
```

</details>

## Приложения iWe для браузера и Mac

iWe — блочный редактор на том же движке, что и CLI. Движок написан на Rust. Выберите сочетания клавиш Modern или Vim. Нажмите ⌘K, чтобы открыть заметку или добавить ссылку на неё. При переименовании заметки ссылки обновляются. Графики и диаграммы Mermaid отображаются прямо на странице.

**В браузере · [app.iwe.md](https://app.iwe.md/?ref=readme-web)** · без установки · вход в аккаунт по желанию

Начните с пустого рабочего пространства, шаблона или папки с файлами Markdown. Заметки хранятся в браузере. Войдите в аккаунт, чтобы хранить их в облаке, синхронизировать и публиковать на `<name>.iwe.pub`. В любой момент можно скачать ZIP-архив.

**На Mac · [Скачать DMG](https://iwe.md/app/?ref=readme-download)** · бесплатно · macOS 15 или новее · работает с вашей папкой без интернета

Нативное приложение на SwiftUI редактирует файлы на месте, поэтому другие инструменты могут работать с той же папкой. Наблюдайте за тем, как Claude Code или Codex правит открытый документ. Все изменения за один запуск агента можно отменить одним действием.

**Агент пишет прямо на странице** (2 мин) — Claude Code сокращает абзац, пишет новый раздел и добавляет график открытых ошибок. График обновляется при каждой смене статуса ошибки.

https://github.com/user-attachments/assets/e57763df-46c9-4aea-92a2-ddd0d1010091

**[Другие снимки экрана и видео на iwe.md →](https://iwe.md/app/?ref=readme-video#videos)**

## Шаблоны рабочих пространств

Шаблон содержит начальный набор документов, схемы и настройки рабочего пространства, а также инструкции и навыки для агента. Каждый шаблон — обычный репозиторий файлов Markdown, который можно изучить перед использованием.

- [Dev Workspace](https://github.com/iwe-org/dev-workspace) — База знаний программного проекта, которую ведёт ваш агент-разработчик. Граф объединяет сведения о продукте, спецификации, планы, ошибки, релизы и накопленный опыт.
- [Marketing Workspace](https://github.com/iwe-org/marketing-workspace) — История кампаний для маркетингового агента. Включает 67 площадок для анонсов, CRM, публикации, ответы и контакты потенциальных клиентов.
- [Seventeen Centuries](https://github.com/iwe-org/seventeen-centuries-workspace) — Марк Аврелий, Макиавелли и Ницше в одном графе из 843 отрывков и 331 понятия. Из них 42 понятия можно проследить во всех трёх книгах.

Клонируйте репозиторий шаблона и работайте в этой папке через CLI или редактор. Чтобы начать в iWe, выберите **New workspace…** в [браузере](https://app.iwe.md/?ref=readme-templates) или File ▸ New Workspace from Template… на Mac. В [каталоге шаблонов](https://github.com/iwe-org/templates) есть другие варианты и инструкции по добавлению своего шаблона.

## CLI

| Команда | Назначение |
|---|---|
| `find` | Выполняет нечёткий и полнотекстовый поиск с ранжированием и фильтрует результаты по метаданным и связям графа |
| `retrieve` | Возвращает документ и связанный с ним контекст за один вызов |
| `tree` | Показывает иерархию от любой начальной точки |
| `update` | Изменяет метаданные и выбранные блоки с проверками перед записью |
| `schema` | Определяет схемы по документам хранилища или проверяет документы по схемам |

Получите текст решения и посмотрите, какая заметка его включает.

`````console
$ iwe retrieve -k storage
````markdown #storage
---
title: Storage
frontmatter:
  status: draft
includedBy:
- key: decisions
  title: Decisions
---

# Storage
````
`````

Все команды, в том числе `new`, `extract`, `inline`, `rename`, `delete`, `squash`, `stats`, `normalize` и `export`, описаны в [справочнике CLI](https://iwe.md/docs/cli/). В репозитории есть [примеры рабочих процессов](docs/cli-workflows.md).

## Интеграция с редакторами

Языковой сервер IWE для Markdown поддерживает навигацию, обратные ссылки, автодополнение и форматирование. При переименовании заметки ссылки обновляются автоматически.

[Neovim](https://iwe.md/docs/editors/neovim/) · [Helix](https://iwe.md/docs/editors/helix/) · [VS Code](https://iwe.md/docs/editors/vscode/) · [Zed](https://iwe.md/docs/editors/zed/)

## Как принять участие

Некоторые проекты уже используют IWE для хранения памяти агентов или работы с графами в других инструментах. Посмотрите [список проектов](https://github.com/iwe-org/iwe/discussions/362) и добавьте свой, чтобы мы знали, что нельзя ломать. Сейчас для интеграции поддерживаются CLI и MCP-сервер.

В [Discussions](https://github.com/iwe-org/iwe/discussions) можно задать вопрос, рассказать о трудностях или поделиться опытом использования IWE. Вы также можете сообщить об [ошибке](https://github.com/iwe-org/iwe/issues) или помочь улучшить [документацию](docs/).

Если IWE вам полезен, поставьте звезду, чтобы другим было проще его найти.

**Сообщество:** [Twitter/X](https://x.com/iwe_md) · [Reddit](https://www.reddit.com/r/iwe/) · [Discussions](https://github.com/iwe-org/iwe/discussions)

## Лицензия

[Apache License 2.0](LICENSE-APACHE)
