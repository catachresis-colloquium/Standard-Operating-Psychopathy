module Main

%default total

-- Private worker v1. Only the lobby can resolve a capability to a Seat.
data Seat = Margaret | Dennis

data Op = View | Act Integer String

-- Success replies carry a page belonging to the requesting seat.
-- The payload stays abstract. Rust alone determines its contents.
data Page : Seat -> Type where
  Personal : Page s

data Reply : Seat -> Op -> Type where
  Seen : Page s -> Reply s View
  Applied : Page s -> Reply s (Act n w)
  Retry : Page s -> Reply s (Act n w)
  Refused : Reply s op

record Cursor where
  constructor Last
  number : Integer
  word : String

record Session where
  constructor Live
  margaret : Cursor
  dennis : Cursor

cursor : Seat -> Session -> Cursor
cursor Margaret = margaret
cursor Dennis = dennis

advance : Seat -> Cursor -> Session -> Session
advance Margaret c game = { margaret := c } game
advance Dennis c game = { dennis := c } game

valid : Integer -> String -> Bool
valid n w = n >= 1 && n <= 4294967295 &&
            length w >= 1 && length w <= 16 &&
            all (\c => c >= 'a' && c <= 'z') (unpack w)

-- Legality is supplied by the scenario, never by a client. A retry
-- precedes the legality check because the earlier action changed the game.
step : Session -> (s : Seat) -> (op : Op) -> Bool -> (Session, Reply s op)
step game s View _ = (game, Seen Personal)
step game s (Act n w) legal =
  let prev = cursor s game in
  if not (valid n w) then (game, Refused)
  else if n == prev.number && w == prev.word then (game, Retry Personal)
  else if n == prev.number + 1 && legal
       then (advance s (Last n w) game, Applied Personal)
       else (game, Refused)

tag : Reply s op -> String
tag (Seen _) = "V"
tag (Applied _) = "A"
tag (Retry _) = "R"
tag Refused = "X"

seat : Seat -> String
seat Margaret = "m"
seat Dennis = "d"

packet : Seat -> Op -> String
packet s View = seat s
packet s (Act n w) = seat s ++ " " ++ show n ++ " " ++ w

data Input = Ask Seat Op Bool

trace : Session -> List Input -> List String
trace _ [] = []
trace game (Ask s op legal :: rest) =
  let (next, result) = step game s op legal in
  (tag result ++ "\t" ++ packet s op) :: trace next rest

main : IO ()
main = traverse_ putStrLn $ trace (Live (Last 0 "") (Last 0 ""))
  [ Ask Margaret View False
  , Ask Dennis View False
  , Ask Margaret (Act 0 "walk") True
  , Ask Margaret (Act 4294967296 "walk") True
  , Ask Margaret (Act 2 "walk") True
  , Ask Margaret (Act 1 "brew") False
  , Ask Margaret (Act 1 "walk") True
  , Ask Dennis View False
  , Ask Margaret (Act 1 "walk") False
  , Ask Margaret (Act 1 "tin") True
  , Ask Dennis (Act 1 "walk") True
  , Ask Margaret (Act 2 "tin") True
  , Ask Margaret (Act 1 "walk") True
  , Ask Dennis (Act 1 "walk") False
  , Ask Margaret (Act 3 "take") True
  , Ask Dennis View False
  , Ask Margaret View False
  ]
