defmodule Ward.MixProject do
  use Mix.Project

  def project, do: [app: :ward, version: "0.1.0", elixir: "~> 1.16", deps: []]
  def application, do: [mod: {Ward, []}]
end
