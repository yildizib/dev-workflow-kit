// devflow:plugin (written by `devflow setup opencode`; take it away with `devflow setup opencode --remove`)
// Hands what the agent is about to do to the program of devflow in this project, which decides as it
// does for every agent tool. Only a block is possible here: a tool call that is not allowed throws.
import { spawnSync } from "node:child_process"

const models = new Map()

function ask(directory, name, event) {
  const program = `"$(git rev-parse --show-toplevel)"/.devflow/bin/devflow hook ${name} opencode`
  const run = spawnSync("sh", ["-c", program], {
    cwd: directory,
    input: JSON.stringify(event),
    encoding: "utf8",
    timeout: 20000,
  })
  // Without the program of devflow, or when it fails, the call goes its own way.
  if (run.error || run.status !== 0) return undefined
  try {
    return run.stdout.trim() ? JSON.parse(run.stdout) : undefined
  } catch {
    return undefined
  }
}

export default {
  id: "devflow",
  async setup(ctx) {
    const directory = ctx.location.directory
    await ctx.session.hook("context", (event) => {
      models.set(event.sessionID, event.model.id)
    })
    const eventOf = (event) => ({
      session_id: event.sessionID,
      model: models.get(event.sessionID) ?? "",
      cwd: directory,
      tool_name: event.tool,
      tool_input: event.input ?? {},
    })
    await ctx.tool.hook("execute.before", (event) => {
      const answer = ask(directory, "pre-tool-use", eventOf(event))?.hookSpecificOutput
      if (answer?.permissionDecision === "deny") {
        throw new Error(answer.permissionDecisionReason ?? "devflow does not allow this step")
      }
    })
    await ctx.tool.hook("execute.after", (event) => {
      if (event.tool === "shell" && event.status === "completed") {
        ask(directory, "post-tool-use", eventOf(event))
      }
    })
  },
}
