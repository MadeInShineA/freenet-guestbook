-- Inlay hints (toggle with <space>h)
local inlay_hints = {
  inlayHints = {
    parameterNames = { enabled = "literals" },
    parameterTypes = { enabled = true },
    variableTypes = { enabled = true },
    functionLikeReturnTypes = { enabled = true },
  },
}

-- vtsls: load the Vue TypeScript plugin and attach to .vue files,
-- so TypeScript in <script> works together with vue_ls.
vim.lsp.config("vtsls", {
  filetypes = { "javascript", "javascriptreact", "typescript", "typescriptreact", "vue" },
  settings = {
    typescript = inlay_hints,
    javascript = inlay_hints,
  },
  before_init = function(_, config)
    local bin = vim.fn.exepath("vue-language-server")
    if bin == "" then return end
    local root = vim.fn.fnamemodify(vim.fn.resolve(bin), ":h:h")
    config.settings = vim.tbl_deep_extend("force", config.settings or {}, {
      vtsls = { tsserver = { globalPlugins = { {
        name = "@vue/typescript-plugin",
        location = root .. "/lib/language-tools/packages/language-server",
        languages = { "vue" },
        configNamespace = "typescript",
      } } } },
    })
  end,
})

-- Prettier (from ui/node_modules) on save for the front-end files
local conform = require("conform")
for _, ft in ipairs({ "vue", "typescript", "javascript", "css", "json", "html" }) do
  conform.formatters_by_ft[ft] = { "prettier" }
end

-- rust-analyzer: enable the ts-rs feature so the export code is analyzed
vim.lsp.config("rust_analyzer", {
  settings = {
    ["rust-analyzer"] = {
      cargo = { features = { "guestbook-common/ts-rs" } },
    },
  },
})
