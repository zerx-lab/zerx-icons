/** 示例附件,各目标用同一套:一张 64×64 的 PNG 照片和一份 PDF。 */
const PHOTO =
  "iVBORw0KGgoAAAANSUhEUgAAAEAAAABACAIAAAAlC+aJAAACj0lEQVR42tXPaU8TQQDG8ed7KJ54cIoa5KbUclSKtNIiCEg8iUiIZ4gaiRoECQopIqIgeIIEUkQQIUUqgrfBYIh3MBjvK/EbaJNNmqbHdrbdne0kv5cz/3kGW4//YhqKKn8wDcUnvjMNpdVfmYbdNV+Yhn0nPzENZbUfmYaDdTNMQ7nxA9NwtH6aaag4/Z5pqDrzlmmoaXzDNNQ2vZLdv98Wr+/CeO6lXKy7nQmNoKF5ShYu13MEdXC25QV9POs55Ck0t05S5nE9h7CG1rbnlBF+gLCGSxcnKCP8AGENVy8/o4lwPYckiI4rTygjXE9YQ9e1x5QRfoCwBlP7Q8oIP0BYQ+/1B/R5XE+eQn/nuCx41gvqYLBrTC4u1wuNwNw9Kjvrbq/vYsRkYRpGe0aYhvEbw0zDo5tmoQpL2zhe3BUdnvYNkSsoueBMUEF0mLh1m0T+zhZ+hB3RYXJggF9e8XlyHmuiw9Rgvzu5O5q8w9MUHV4P9bmUU9ToC3dZ0eGdudfB+u0NYnGOiw7Twz02hm31UrB/QnSYuWOy0m8xSo17iEeEOtuex/McZG2uo+mzpdvZslSDOy7P24Nu0ynKvt3tsglP0ZOwv+IA2sIaWYQlrxPq571OZ8jcWE1TqErnuz9jHTbIKKiiI0SpFdff++1W0ORXSi04aa10kL6hQjrBigypQZ17TApBiRo6kJZzRERL49dQhtTsclEsiVPLAimGwz5aHJsmI6j0h7y2KDpFdliddUCowKhk/wGlroxc4CqVv4FCu5/Ewkilf0Ji5l5+C1Ym+TMkZOxxZ/4Khf9DnGaXg3nLExiC2PRSm7kR8cxBjLrEak54HKMQEBbDNASERjMNs0OimIZZQZFM+w+4lRWI/ifnwAAAAABJRU5ErkJggg==";

export const photo = new File([Uint8Array.from(atob(PHOTO), (char) => char.charCodeAt(0))], "mountains.png", {
  type: "image/png",
  lastModified: 0,
});

export const brief = new File(["%PDF-1.4\n%%EOF\n"], "project-brief.pdf", { type: "application/pdf", lastModified: 0 });
