defmodule Ward.Session do
  @moduledoc false
  # Serialises requests and owns the worker. Never silently restart a dead
  # session as an empty game. Only a dead *worker* is recoverable here.
  use GenServer, restart: :temporary
  alias Ward.Worker

  def start_link(args), do: GenServer.start_link(__MODULE__, args)

  @impl true
  def init({seats, options}) do
    Process.flag(:trap_exit, true)

    case Worker.open(options, []) do
      {:ok, port} -> {:ok, %{seats: seats, options: options, port: port, log: []}}
      :fault -> {:stop, :worker_unavailable}
    end
  end

  @impl true
  def handle_call({:close, a, b}, _from, state) when a != b do
    if Map.has_key?(state.seats, a) and Map.has_key?(state.seats, b) do
      if is_port(state.port), do: Worker.close(state.port)
      {:stop, :normal, :ok, state}
    else
      {:reply, {:error, :unavailable}, state}
    end
  end

  def handle_call({key, op}, _from, state) do
    with {:ok, seat} <- Map.fetch(state.seats, key),
         {:ok, packet} <- encode(seat, op),
         {:ok, port} <- worker(state) do
      state = %{state | port: port}

      case Worker.request(port, packet) do
        <<?V, page::binary>> when op == :view ->
          {:reply, {:ok, page}, state}

        <<?A, page::binary>> when op != :view ->
          {:reply, {:applied, page}, %{state | log: [packet | state.log]}}

        <<?R, page::binary>> when op != :view ->
          {:reply, {:retry, page}, state}

        "X" ->
          {:reply, {:error, :unavailable}, state}

        _ ->
          # On an ambiguous outcome, abandon this generation. The next call
          # restores only acknowledged writes and the caller can retry.
          Worker.close(port)
          {:reply, {:error, :worker_unavailable}, %{state | port: nil}}
      end
    else
      :error -> {:reply, {:error, :unavailable}, state}
      :fault -> {:reply, {:error, :worker_unavailable}, %{state | port: nil}}
    end
  end

  def handle_call(_, _from, state), do: {:reply, {:error, :unavailable}, state}

  # Framing checks only. The complete game vocabulary and legality rules
  # live in Rust. No client-supplied seat, interpolation or atom creation.
  defp encode(seat, :view), do: {:ok, seat}

  defp encode(seat, {:act, n, word})
       when is_integer(n) and n in 1..4_294_967_295 and is_binary(word) and
              byte_size(word) in 1..16 do
    if Enum.all?(:binary.bin_to_list(word), &(&1 in ?a..?z)),
      do: {:ok, "#{seat} #{n} #{word}"},
      else: :error
  end

  defp encode(_, _), do: :error

  defp worker(%{port: port, options: options, log: log}) do
    if is_port(port) and Port.info(port) != nil, do: {:ok, port}, else: Worker.open(options, log)
  end

  @impl true
  def handle_info({port, {:exit_status, _}}, %{port: port} = state),
    do: {:noreply, %{state | port: nil}}

  def handle_info({:EXIT, port, _}, %{port: port} = state), do: {:noreply, %{state | port: nil}}
  # Late messages from discarded generations do not belong to this worker.
  def handle_info(_, state), do: {:noreply, state}

  @impl true
  def format_status(status) do
    Map.new(status, fn
      {:state, _} -> {:state, :private}
      {:message, _} -> {:message, :private}
      {:log, _} -> {:log, []}
      field -> field
    end)
  end
end
