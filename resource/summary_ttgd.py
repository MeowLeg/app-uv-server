# encoding=utf-8

import datetime
import sqlite3


def calculate_date_str(
    base_date_str: str, days_offset: int, output_format: str = "%Y-%m-%d"
) -> str:
    """
    根据基准日期字符串和天数偏移量，计算并返回新的日期字符串
    :param base_date_str: 基准日期字符串（格式：YYYY-MM-DD，如"2026-03-01"）
    :param days_offset: 天数偏移量（正数=加天数，负数=减天数）
    :param output_format: 输出格式（默认"%Y-%m-%d"，即"2026-03-01"）
    :return: 计算后的日期字符串
    """
    try:
        # 1. 解析基准日期字符串（严格匹配YYYY-MM-DD格式）
        base_date = datetime.datetime.strptime(base_date_str, "%Y-%m-%d").date()

        # 2. 计算偏移后的日期
        offset_date = base_date + datetime.timedelta(days=days_offset)

        # 3. 格式化为指定字符串
        return offset_date.strftime(output_format)

    except ValueError as e:
        raise ValueError(
            f"日期格式错误！请输入'YYYY-MM-DD'格式的日期，错误详情：{str(e)}"
        )
    except Exception as e:
        raise RuntimeError(f"日期计算失败：{str(e)}")


def main():
    sql = """
    select count(*) from msg 
	where json_extract(msg, '$.name') = 'duration' 
		and json_extract(msg, '$.elapsed') > 0
		and edge_code in ('ttgd_20250909_0001','ttgd_20250909_0002','ttgd_20250909_0003','ttgd_20250909_0004','ttgd_20250909_0005') 
		and create_time > '{} 00:00:00' and create_time < '{} 23:59:59'
    """
    start_date = "2026-03-02"
    conn = sqlite3.connect("../app_uv_bak.db")
    cur = conn.cursor()
    for i in range(18):
        end_date = calculate_date_str(start_date, i)
        r: sqlite3.Row = cur.execute(sql.format(end_date, end_date)).fetchone()
        print(f"{end_date} {r[0]}")


if __name__ == "__main__":
    main()
