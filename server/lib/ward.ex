defmodule Ward do
  @moduledoc """
  Local OTP lobby. One supervised session per ward. The trusted lobby gives
  each player only their own handle. References work inside this VM, not
  as Internet credentials. No sockets or durable match storage here.
  """
  use Application

  @impl true
  def start(_type, _args) do
    DynamicSupervisor.start_link(strategy: :one_for_one, name: Ward.Sessions)
  end

  defmodule Seat do
    @moduledoc false
    @derive {Inspect, only: [:session]}
    defstruct [:session, :key]
  end

  @doc "Start a game. Worker path and scenario flags are trusted host settings."
  def open(options \\ []) do
    defaults = [
      worker: Path.expand("../../target/debug/sop-ward", __DIR__),
      drawer: false,
      len_checks: false
    ]

    options = Keyword.validate!(options, defaults)
    margaret = make_ref()
    dennis = make_ref()
    seats = %{margaret => "m", dennis => "d"}

    with {:ok, pid} <-
           DynamicSupervisor.start_child(Ward.Sessions, {Ward.Session, {seats, options}}) do
      {:ok, %Seat{session: pid, key: margaret}, %Seat{session: pid, key: dennis}}
    end
  end

  @doc "End the local rehearsal and discard its journal. The lobby retains both handles."
  def close(%Seat{session: session, key: a}, %Seat{session: session, key: b}),
    do: GenServer.call(session, {:close, a, b})

  def close(%Seat{}, %Seat{}), do: {:error, :unavailable}

  @doc "Initial view or reconnect: a fresh personal page, never a replay."
  def view(%Seat{session: session, key: key}), do: GenServer.call(session, {key, :view})

  @doc "Use the number on your last page. Retry a lost reply with the same number and word."
  def act(%Seat{session: session, key: key}, number, word) do
    GenServer.call(session, {key, {:act, number, word}})
  end
end
