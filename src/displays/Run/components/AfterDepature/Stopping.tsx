import { OpInfoAndHandler } from "../../Display";

export default function Stopping({
  dispInfo,
  availableActions,
  runAction,
}: OpInfoAndHandler<"stopping">) {
  return <p>Stopping...</p>;
}
// stoppingはフロントへ露出しないように修正しよう
