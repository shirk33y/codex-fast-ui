# ChatGPT-style UI references

Goal: clone the interaction quality and visual rhythm of ChatGPT-style chat,
then adapt it to Codex thread events. Do not clone product backend structure.

## Recommendation

Use three reference layers:

1. `assistant-ui` for production AI-chat interaction patterns.
2. `ai-elements` for Tailwind/shadcn AI primitives and visual vocabulary.
3. `shadcn-chat` for the smallest copyable chat skeleton.

For Dioxus, port the component shape and Tailwind classes, not the React state
model. Keep Codex state in Dioxus hooks/signals and keep views mostly
presentational.

## Cloned references

| Repo | Path | CMM project | Role |
|---|---|---|---|
| `assistant-ui/assistant-ui` | `~/stuff/assistant-ui` | `var-home-shirk3y-stuff-assistant-ui` | Best interaction model |
| `vercel/ai-elements` | `~/stuff/ai-elements` | `var-home-shirk3y-stuff-ai-elements` | Best primitive inventory |
| `jakobhoeg/shadcn-chat` | `~/stuff/shadcn-chat` | `var-home-shirk3y-stuff-shadcn-chat` | Smallest Tailwind skeleton |
| `mckaywrigley/chatbot-ui` | `~/stuff/chatbot-ui` | `var-home-shirk3y-stuff-chatbot-ui` | Full app behavior reference |
| `CommandCodeAI/langui` | `~/stuff/langui` | `var-home-shirk3y-stuff-langui` | Copy-paste Tailwind snippets |

## Findings

### assistant-ui

Best source for behavior:

- centered empty-thread composer
- sticky bottom composer
- scroll-to-bottom affordance
- suggestions
- editable user messages
- assistant/user branching
- reasoning sections
- tool groups and tool fallback rendering
- attachment handling

It is not a fork base for this project because it is React-specific and brings
its own runtime model. It is a very good behavioral spec.

### ai-elements

Best source for reusable AI UI primitives:

- `conversation`
- `message`
- `prompt-input`
- `reasoning`
- `tool`
- `code-block`
- `terminal`
- `artifact`
- `attachments`
- `sources`
- `task`
- `plan`
- `confirmation`
- `file-tree`
- `web-preview`

This is the closest match to Codex needs. Its components are shadcn/Tailwind
style, so they are realistic to port to Dioxus component-by-component.

### shadcn-chat

Best minimal skeleton:

- `chat-bubble`
- `chat-input`
- `chat-message-list`
- `expandable-chat`
- `message-loading`

Use this when a Codex component needs a small, clear Tailwind starting point
instead of a full abstraction.

### chatbot-ui

Useful for full-product behavior:

- chat history loading
- scroll buttons
- prompt picker
- tool picker
- assistant picker
- settings panels
- file display
- edit/retry behavior

It is too application-specific to port directly.

### langui

Useful for theme fragments and prompt-related snippets:

- prompt inputs
- prompt messages
- prompt suggestions
- prompt history panels
- prompt containers
- cards/buttons/badges

It is less useful for architecture because the repo is mostly a component
gallery around MDX snippets.

## Dioxus porting plan

Start with these Dioxus components:

1. `ThreadViewport` from `assistant-ui` / `ai-elements Conversation`.
2. `Composer` from `ai-elements PromptInput`.
3. `UserMessageView` and `AgentMessageView` from `ai-elements Message`.
4. `ReasoningView` from `assistant-ui` and `ai-elements Reasoning`.
5. `ToolGroup`, `ToolHeader`, and `ToolCallView` from `assistant-ui ToolGroup`.
6. `CommandExecView` from `ai-elements Terminal`.
7. `CodeBlock` from `ai-elements CodeBlock`.
8. `AttachmentStrip` from `assistant-ui` / `ai-elements Attachments`.
9. `ScrollToBottom` from `ai-elements ConversationScrollButton`.
10. `EmptyThreadWelcome` from `assistant-ui ThreadWelcome`.

Avoid porting React contexts directly. In Dioxus, expose hook-like functions:

- `use_thread_store`
- `use_thread_cache`
- `use_event_stream`
- `use_scroll_anchor`
- `use_composer`
- `use_approval_queue`

Views should receive normalized `ThreadItemViewModel` data and emit callbacks.

## Tailwind conversion guidance

Direct conversion from existing web pages is useful for discovering theme
tokens, spacing, borders, typography, and repeated class clusters. It is not a
good way to generate final Dioxus components.

Better flow:

1. Extract or copy Tailwind classes from reference components.
2. Normalize repeated groups into Dioxus component props/variants.
3. Map colors to project CSS variables.
4. Keep structural classes close to the component.
5. Avoid generated arbitrary classes unless they encode a real layout need.

`ai-elements` and `assistant-ui` are better inputs than arbitrary page snapshots
because their classes already describe reusable components.

## Current verdict

Best path: build a Dioxus-native renderer with Tailwind classes ported from
`ai-elements` and interaction behavior copied from `assistant-ui`. Use
`shadcn-chat` for small reference components and `chatbot-ui` only when a
workflow question is unclear.
