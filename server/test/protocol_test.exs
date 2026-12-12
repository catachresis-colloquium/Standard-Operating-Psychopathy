defmodule Ward.ProtocolTest do
  use ExUnit.Case, async: true

  test "v1 rejects empty, corrupt and unknown replies before startup, replay or delivery" do
    for reply <- ["", "Xextra", "V", "R", "A", <<?A, 255>>, "Zpage"] do
      assert Ward.Worker.validate(reply) == :fault
    end
  end

  test "Idris v1 trace through the lobby, session and real port" do
    {:ok, m, d} = Ward.open()
    on_exit(fn -> DynamicSupervisor.terminate_child(Ward.Sessions, m.session) end)
    seats = %{"m" => m, "d" => d}

    rows =
      File.read!(Path.expand("../../verification/session/v1.tsv", __DIR__))
      |> String.split("\n", trim: true)

    assert rows != []

    for row <- rows do
      [tag, packet] = String.split(row, "\t")
      [key | args] = String.split(packet, " ")
      seat = Map.fetch!(seats, key)
      before = :sys.get_state(m.session).log

      result =
        case args do
          [] -> Ward.view(seat)
          [n, word] -> Ward.act(seat, String.to_integer(n), word)
        end

      case tag do
        "X" ->
          assert result == {:error, :unavailable}

        _ ->
          status = Map.fetch!(%{"V" => :ok, "A" => :applied, "R" => :retry}, tag)
          assert {^status, page} = result
          assert {:ok, ^page} = Ward.view(seat)
          assert page =~ Map.fetch!(%{"m" => "Margaret", "d" => "Dennis"}, key)
      end

      expected = if tag == "A", do: [packet | before], else: before
      assert :sys.get_state(m.session).log == expected
    end

    pages = Enum.map([m, d], &Ward.view/1)
    Port.close(:sys.get_state(m.session).port)
    assert Enum.map([m, d], &Ward.view/1) == pages
    assert {:retry, _} = Ward.act(m, 3, "take")
  end
end
