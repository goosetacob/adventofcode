# import "sample.txt" as input : Str
import "input.txt" as input : Str

main! = |_args| {
	echo!(input)

	cids = input.trim().split_on("\n")

	# container_id_lookup = Dict.empty()
	incr = |cid| match cid {
		Err(Missing) => Ok(1)
		Ok(value) => Ok(value + 1)
	}

	container_id_lookup = cids.fold(Dict.empty(), |curr_lookup, cid| curr_lookup.update(cid, incr))
	container_id_lookup_sorted =
		container_id_lookup
			|> Dict.to_list
			|> List.sort_by(|(_k, v)| v)

	# for cid in container_ids {
	# 	container_id_lookup = Dict.update(container_id_lookup, cid, incr)
	# }

	echo!(Str.inspect(cids))
	echo!("\n")
	echo!(Str.inspect(container_id_lookup))
	echo!("\n")
	echo!(Str.inspect(container_id_lookup_sorted))
	echo!("\n")

	# take the last 3 and multiply
	# top3_cid = container_id_lookup_sorted.take_last(3).map_try(|cid_tuple| I64.from_str(cid_tuple.0))?
	top3_cid = container_id_lookup_sorted.take_first(3).map_try(|cid_tuple| I64.from_str(cid_tuple.0))?
	echo!(Str.inspect(top3_cid))
	echo!("\n")

	product = top3_cid.fold(1, |curr_product, cid| curr_product * cid)
	echo!(product.to_str())
	echo!("\n")

	Ok({})
}
