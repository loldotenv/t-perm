export type EventId =
    | "333" | "222" | "444" | "555" | "666" | "777" | "333bf" | "333oh"
    | "clock" | "minx" | "pyram" | "skewb" | "sq1" | "444bf" | "555bf" | "fto";

export const EVENTS: readonly EventId[];

export function createScrambler(
    options?: {
        source?: BufferSource | WebAssembly.Module | Promise<BufferSource | WebAssembly.Module>;
        large?: boolean;
    },
): Promise<(event: EventId) => string>;
