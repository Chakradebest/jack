/** Jack's characters. Each is one solid shape on a 24 by 26 grid, with its tip at 3, 3. */
type Shape = { name: string; body: string; eyes?: [number, number][]; line?: string };

const ROUND = "M3 3 14.5 5.6A7.5 7.5 0 1 1 5.6 14.5Z";
export const SHAPES: Record<string, Shape> = {
  arrow: { name: "Arrow", body: "M3 3 19.5 9.6 12 12.6 8.8 20.5Z" },
  dart: { name: "Dart", body: "M3 3 21 10 14 13 10 21Z", line: "M4.5 4.5 13 12.5" },
  shard: { name: "Shard", body: "M3 3 20.5 13.5 13.5 20.5Z" },
  pick: { name: "Pick", body: "M3 3C12 2.6 20.4 6.6 20.4 10.6 20.4 15.6 15.6 20.4 10.6 20.4 6.6 20.4 2.6 12 3 3Z" },
  drop: { name: "Drop", body: ROUND },
  gem: { name: "Gem", body: "M3 3 15 3.6 21 10.5 12.5 21 4.6 14.5Z", line: "M4.5 4.5 12 12 19 10.4M12 12 11.8 19" },
  spark: { name: "Spark", body: "M3 3Q12 10 20.5 4 14.5 12 21 21 12 14.5 4 20.5 10 12 3 3Z" },
  bolt: { name: "Bolt", body: "M3 3 18 8.5 13 11.5 20.5 20.5 8 15 12 12Z" },
  leaf: { name: "Leaf", body: "M3 3C14 2 21 8 20 20 8 21 2 14 3 3Z", line: "M7 7 16 16" },
  heart: { name: "Heart", body: "M3 3C10 3.2 17 4.2 19.6 8.4A5 5 0 0 1 15 15.2 5 5 0 0 1 8.2 19.8C4.2 17 3.2 10 3 3Z" },
  flame: { name: "Flame", body: "M3 3C9 5 10.4 7.4 12 8.6 12.6 6.8 14 5.4 14 5.4 19.6 9 21 13 20 16.4A7.5 7.5 0 0 1 6 16C5 12 5.4 8 3 3Z" },
  moon: { name: "Moon", body: "M3 3C15 1 23.5 10 20 21 17.5 14.5 10 6.5 3 3Z" },
  buddy: { name: "Buddy", body: ROUND, eyes: [[10.8, 12.6], [16, 12.6]] },
  robot: { name: "Robot", body: "M3 3 9.5 6H18A2.5 2.5 0 0 1 20.5 8.5V17A2.5 2.5 0 0 1 18 19.5H8.5A2.5 2.5 0 0 1 6 17V9.5Z", eyes: [[10.8, 12.4], [16, 12.4]] },
  ghost: { name: "Ghost", body: "M3 3C12 1.5 20.5 5 20.5 13V21.5L17.4 19 14.2 21.5 11 19 7.8 21.5V13C7.8 9 6 6 3 3Z", eyes: [[12.2, 11.4], [16.8, 11.4]] },
  cat: { name: "Cat", body: "M3 3 11 6.2 19 3.6 20.4 12A8 8 0 1 1 5 12Z", eyes: [[9.8, 13.4], [15.8, 13.4]] },
  bunny: { name: "Bunny", body: "M3 3C7 3 10 6 10.6 10 11.5 9.7 13.5 9.7 14.6 10 14.6 6 16.5 3.4 19 3 20.4 6 19.8 9.6 18.4 12A7 7 0 1 1 6.8 12.4C4.4 10 3 6.6 3 3Z", eyes: [[10.2, 15.4], [15.4, 15.4]] },
  bear: { name: "Bear", body: "M3 3C6 2.6 8.4 3.6 9.6 5.6A9 9 0 0 1 15.6 5.6C17 3.8 20 4 20.6 6.2 21 8 20 9.4 19 9.8A8 8 0 1 1 5.4 10.4C3.6 8.6 2.8 6 3 3Z", eyes: [[9.8, 12.4], [15, 12.4]] },
  bird: { name: "Bird", body: "M3 3 10 5.2C16 4 20.6 8 20.4 14L21.4 20.5 15.5 18.8C9 19.6 5 15 5.6 9.4Z", eyes: [[11, 10]] },
  fish: { name: "Fish", body: "M3 3C11 2.6 17 6.4 17.6 12.4L21 17.5 16.4 16.8 17 21.4 12.2 17.8C6.4 17 2.6 11 3 3Z", eyes: [[8.8, 8.6]] },
};
export const shapeOf = (name?: string) => SHAPES[name ?? ""] ?? SHAPES.arrow;
