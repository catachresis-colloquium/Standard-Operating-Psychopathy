defmodule Ward.Worker do
  @moduledoc false
  # One outstanding request at a time; :packet, 2 separates multiline pages.
  # No shell, no stderr mixed into the port, no speculative retry.
  def open(options, log) do
    args =
      ["--worker"] ++
        for(
          {key, flag} <- [drawer: "--drawer", len_checks: "--len-checks"],
          options[key],
          do: flag
        )

    port =
      Port.open({:spawn_executable, options[:worker]}, [
        :binary,
        {:packet, 2},
        :exit_status,
        args: args
      ])

    # Fail closed on a bad worker or an invalid replay; never publish a
    # partially restored port, nor pass a replayed page to the caller.
    if match?(<<?V, _::binary>>, request(port, "m")) and
         Enum.all?(Enum.reverse(log), &match?(<<?A, _::binary>>, request(port, &1))) do
      {:ok, port}
    else
      close(port)
      :fault
    end
  rescue
    ErlangError -> :fault
  end

  def request(port, packet) do
    Port.command(port, packet)

    receive do
      {^port, {:data, page}} -> validate(page)
      {^port, {:exit_status, _}} -> :fault
      {:EXIT, ^port, _} -> :fault
    after
      2_000 -> :fault
    end
  rescue
    ArgumentError -> :fault
  end

  def validate("X"), do: "X"

  def validate(<<tag, page::binary>> = reply) when tag in [?V, ?A, ?R] and page != "" do
    if String.valid?(page), do: reply, else: :fault
  end

  def validate(_), do: :fault

  def close(port) do
    Port.close(port)
  rescue
    ArgumentError -> :ok
  end
end
