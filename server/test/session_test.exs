defmodule Ward.SessionTest do
  use ExUnit.Case, async: true

  defp open!(options \\ []) do
    assert {:ok, m, d} = Ward.open(options)
    on_exit(fn -> DynamicSupervisor.terminate_child(Ward.Sessions, m.session) end)
    {m, d}
  end

  defp play(seat, words, start \\ 1) do
    for {word, n} <- Enum.with_index(words, start) do
      assert {:applied, page} = Ward.act(seat, n, word)
      page
    end
  end

  test "the handle, not the text, chooses the seat; a reconnect reads only one page" do
    {m, d} = open!()
    {other, _} = open!()
    assert {:ok, margaret} = Ward.view(m)
    assert margaret =~ "biscuit tin"
    assert {:ok, dennis} = Ward.view(d)
    refute dennis =~ "biscuit tin"
    assert {:error, :unavailable} = Ward.view(%{d | key: other.key})

    for bad <- ["m", "m 1 walk", "walk\nm", "walk ", "walk\0", :walk, nil] do
      assert {:error, :unavailable} = Ward.act(d, 1, bad)
    end

    assert {:error, :unavailable} = Ward.act(d, 2, "walk")
    play(m, ~w(walk tin take))
    assert {:ok, ^dennis} = Task.async(fn -> Ward.view(d) end) |> Task.await()
  end

  test "the lobby can release a port and its journal but one seat cannot end the session" do
    {m, d} = open!()
    {other, _} = open!()
    old = :sys.get_state(m.session).port
    monitor = Process.monitor(m.session)
    assert {:error, :unavailable} = Ward.close(m, m)
    assert {:error, :unavailable} = Ward.close(m, other)
    assert {:error, :unavailable} = Ward.close(m, %{d | key: make_ref()})
    assert {:ok, _} = Ward.view(d)
    assert :ok = Ward.close(m, d)
    assert_receive {:DOWN, ^monitor, :process, _, :normal}
    assert Port.info(old) == nil
    assert {:ok, _} = Ward.view(other)
  end

  test "complete paired pages agree until the authorised question" do
    {m1, d1} = open!()
    {m2, d2} = open!(len_checks: true)
    assert play(m1, ~w(walk tin walk pin)) == play(m2, ~w(walk tin walk pin))
    assert play(d1, ~w(read listen)) == play(d2, ~w(read listen))
    assert {:ok, before} = Ward.view(d1)
    play(m1, ~w(walk take), 5)
    assert {:ok, ^before} = Ward.view(d1)
    assert {:ok, ^before} = Ward.view(d2)
    assert {:applied, copy} = Ward.act(d1, 3, "ask")
    assert {:applied, checked} = Ward.act(d2, 3, "ask")
    assert copy =~ "read it on the board"
    assert checked =~ "looked myself"
  end

  test "a fresh Rust process restores the private opening and only accepted commands" do
    {m, d} = open!(drawer: true, len_checks: true)
    play(m, ~w(walk drawer walk pin))
    play(d, ~w(read listen))
    play(m, ~w(walk take unlock walk cups ready), 5)
    assert {:error, :unavailable} = Ward.act(d, 3, "brew")
    play(d, ~w(ask walk brew ready), 3)
    assert {:ok, before} = Ward.view(d)
    assert before =~ "Afternoon"
    assert before =~ "tea served"
    assert before =~ "cutlery drawer"
    assert before =~ "looked myself"
    assert {:retry, ^before} = Ward.act(d, 6, "ready")
    assert {:ok, margaret} = Ward.view(m)
    old = :sys.get_state(d.session).port
    Port.close(old)
    assert {:ok, ^before} = Ward.view(d)
    refute :sys.get_state(d.session).port == old
    assert {:retry, ^before} = Ward.act(d, 6, "ready")
    assert {:error, :unavailable} = Ward.act(d, 7, "brew")
    assert {:ok, ^margaret} = Ward.view(m)
    refute margaret =~ "looked myself"
  end

  test "status redacts capabilities and the journal; a bad replay does not publish a fresh game" do
    {m, d} = open!()
    play(m, ~w(walk tin))
    status = inspect(:sys.get_status(m.session), limit: :infinity)
    assert status =~ ":private"
    refute status =~ inspect(d.key)
    refute status =~ "m 2 tin"

    :sys.replace_state(m.session, fn state ->
      Port.close(state.port)
      %{state | port: nil, log: ["d 9 brew" | state.log]}
    end)

    assert {:error, :worker_unavailable} = Ward.view(d)
    assert :sys.get_state(m.session).port == nil
  end

  test "a race for the same key has exactly one winner and one fresh observation" do
    {m, d} = open!()
    for seat <- [m, d], do: play(seat, ~w(walk tin))

    pages =
      [m, d]
      |> Enum.map(fn s -> Task.async(fn -> play(s, ["take"], 3) end) end)
      |> Task.await_many()
      |> List.flatten()

    assert Enum.count(pages, &(&1 =~ "in your pocket")) == 1
    assert Enum.count(pages, &(&1 =~ "No key behind")) == 1
  end
end
