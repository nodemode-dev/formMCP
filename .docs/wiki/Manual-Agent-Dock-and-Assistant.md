# Agent Dock and Assistant

The **Agents** row in the side panel (and the Agents menu) lists the agent programs and language model providers on this computer, starts the ones that are installed, and tells you how to install the rest. The Assistant is a small optional panel that runs FormMCP's own menu commands for you through a language model you choose.

## The Agents panel

| Entry | What it does |
| --- | --- |
| Claude Code, Codex, OpenCode, Grok Build, Cursor | start the program in a new terminal (also Agents, Start ...) |
| Antigravity, Ollama | start the program |
| Language model providers | opens Preferences at the provider choice |
| Not found | programs that are not on this computer, each with its maker's install line |
| Open Terminal | a terminal in your home folder |
| Agent Activity and Setup | jumps to the agent cards and the activity |

The panel starts programs; it does not connect them. An agent reaches the Form apps once it is connected on its card ([[Manual-Connecting-Agents]]).

## Providers

Preferences, Assistant, Provider:

1. Choose a provider: OpenCode, OpenCode Go, Anthropic, OpenAI, xAI, Google, OpenRouter, Ollama, LM Studio, or one you added.
2. The address is filled in (change it for Ollama, LM Studio and your own).
3. Type the model, or press **Models** to ask the provider for its list, then **Save**.
4. Type the key and press **Keep**. It goes into the system keychain (or an encrypted file where there is none) and is sent only to that provider's address. **Remove** forgets it.

To add your own: Name, an OpenAI-compatible address (for example https://example.com/v1), Model and Key, then **Add**. **Remove the chosen one** deletes it.

## The Assistant

1. Preferences, Assistant panel: turn it on. **Assistant** appears in the side panel, and Agents, Assistant in the menu.
2. Open it and type what you want, for example "show only the apps with an MCP server". **Send**.
3. It answers by running FormMCP's own menu commands through the chosen model. **Clear** empties the conversation.

The Assistant cannot install apps, read files or reach other sites, and is never offered the editing and window commands. It is off until you turn it on.

## On Android

The panel lists the agents Termux reports (Claude Code, Codex, OpenCode, Grok Build), Ollama by its address, and the providers; Open Termux replaces Open Terminal. Cursor and Antigravity have no Android build. See [[Manual-Android-and-Touch]].

## Related

[[User-Manual]] · [[Manual-Settings-and-Keys]] · [[Agents-and-MCP]]
